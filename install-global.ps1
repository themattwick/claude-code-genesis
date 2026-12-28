<#
.SYNOPSIS
    Makes the brain skills in this clone available in EVERY project, without copying them.

.DESCRIPTION
    The README's install route copies skills into one project's .claude/skills/.
    That is fine for one project and wrong for a machine you work on every day:
    each copy drifts, and "what changed in this skill?" stops having an answer.

    This script links instead of copying. Every brain skill in ~/.claude/skills
    becomes a junction into this clone, so:

      - the skill is available in every project on the machine
      - there is ONE copy of it, and it is this git working tree
      - git pull here updates the skill everywhere at once

    It also registers the two compaction hooks in ~/.claude/settings.json. Those
    are shell commands and hold absolute paths, so they point at this clone.

    If cargo is installed, it also builds tools/brain-search and copies the binary
    to ~/.local/bin (disable with -SkipBrainSearch).

.NOTES
    Safe to re-run. By default an existing skill in ~/.claude/skills is NEVER
    replaced, whether it is a real directory or a link (junction / symlink).
    Pass -Force (or -OverwriteSkills) to replace existing skills; the previous
    copy is kept as a backup next to it.

    A link is never removed with Remove-Item -Recurse: that could follow the link
    and delete the files it points at. Links are removed with .Delete(), which
    removes only the link itself, and only after checking the ReparsePoint attribute.

    Show this help:
        powershell -ExecutionPolicy Bypass -File .\install-global.ps1 -Help

    After it finishes, verify with:
        python .claude\skills\brain-ops\scripts\test_hooks.py
#>
[CmdletBinding()]
param(
    # Skip the hook registration and only link the skills.
    [switch]$SkipHooks,
    # Replace skills that already exist in ~/.claude/skills (a backup is kept).
    [switch]$Force,
    # Same as -Force.
    [switch]$OverwriteSkills,
    # Do not build or install brain-search.
    [switch]$SkipBrainSearch,
    # Print usage and exit.
    [switch]$Help
)

$ErrorActionPreference = 'Stop'

if ($Help) {
    Write-Host 'install-global.ps1 - link the brain skills into ~/.claude/skills for every project.'
    Write-Host ''
    Write-Host 'Usage:'
    Write-Host '    powershell -ExecutionPolicy Bypass -File .\install-global.ps1 [options]'
    Write-Host ''
    Write-Host 'Options:'
    Write-Host '    -SkipHooks         do not touch ~/.claude/settings.json'
    Write-Host '    -Force             replace skills that already exist (backup kept)'
    Write-Host '    -OverwriteSkills   same as -Force'
    Write-Host '    -SkipBrainSearch   do not build tools\brain-search'
    Write-Host '    -Help              show this help'
    Write-Host ''
    Write-Host 'Without -Force or -OverwriteSkills, existing skills and links are left untouched.'
    return
}

$overwrite = [bool]($Force -or $OverwriteSkills)

function Test-IsReparsePoint([string]$Path) {
    if (-not (Test-Path -LiteralPath $Path)) { return $false }
    $item = Get-Item -LiteralPath $Path -Force
    return [bool]($item.Attributes -band [System.IO.FileAttributes]::ReparsePoint)
}

# Classifies an existing global skill: 'missing', 'current' or 'old'.
#   current = a link that points at this clone, or a SKILL.md that mentions 1.15.0
#   old     = a SKILL.md without 1.15.0, or a folder with no SKILL.md at all
# Read-only: nothing is changed or deleted here.
function Get-GlobalSkillState([string]$Path, [string]$ExpectedTarget) {
    if (-not (Test-Path -LiteralPath $Path)) { return 'missing' }
    if (Test-IsReparsePoint $Path) {
        $target = (Get-Item -LiteralPath $Path -Force).Target
        if ($target) {
            foreach ($t in @($target)) {
                if ($t.TrimEnd('\') -ieq $ExpectedTarget.TrimEnd('\')) { return 'current' }
            }
        }
    }
    $md = Join-Path $Path 'SKILL.md'
    if (-not (Test-Path -LiteralPath $md)) { return 'old' }
    $text = Get-Content -LiteralPath $md -Raw -Encoding UTF8
    if ($text -and $text.Contains('1.15.0')) { return 'current' }
    return 'old'
}

# Names of the four brain skills that must be checked for old global copies.
$nazwyBrain = @('brain', 'brain-init', 'brain-ops', 'brain-memory')

function Write-ShadowWarning([string[]]$Names, [string]$SkillsDir) {
    if (-not $Names -or $Names.Count -eq 0) { return }
    Write-Warning ("Older global skills found in {0}: {1}" -f $SkillsDir, ($Names -join ', '))
    Write-Host '  A global skill in ~\.claude\skills OVERRIDES (shadows) the project skill of the same name,'
    Write-Host '  so the old global skills win over the new 1.15.0 skills inside your projects.'
    Write-Host '  To update, run:'
    Write-Host '      powershell -ExecutionPolicy Bypass -File .\install-global.ps1 -Force'
    Write-Host '  -Force replaces the existing skills with links to this clone and keeps a backup of'
    Write-Host '  every real directory as <name>.bak-<timestamp>. Alternatively, move the old global'
    Write-Host '  skill folders away manually (nothing is deleted by this script without -Force).'
}

$klon = $PSScriptRoot
$zrodlo = Join-Path $klon '.claude\skills'
$cel = Join-Path $env:USERPROFILE '.claude\skills'
$ustawienia = Join-Path $env:USERPROFILE '.claude\settings.json'

if (-not (Test-Path -LiteralPath $zrodlo)) { throw "Not a claude-code-genesis clone: $zrodlo is missing." }
if (-not (Test-Path -LiteralPath $cel)) { New-Item -ItemType Directory -Path $cel -Force | Out-Null }

$skille = Get-ChildItem -LiteralPath $zrodlo -Directory | Where-Object { $_.Name -like 'brain*' }
if (-not $skille) { throw "No brain* skills found in $zrodlo." }

# Explicit check of existing global brain skills, before anything is linked.
$staleBefore = @()
foreach ($n in $nazwyBrain) {
    $p = Join-Path $cel $n
    $stan = Get-GlobalSkillState $p (Join-Path $zrodlo $n)
    if ($stan -eq 'old') { $staleBefore += $n }
    if ($stan -ne 'missing') { Write-Host ("found   {0,-14} in {1} ({2})" -f $n, $cel, $stan) }
}
if ($staleBefore.Count -gt 0 -and $overwrite) {
    Write-Host ("Old global skills will be replaced (-Force): {0}" -f ($staleBefore -join ', '))
}

foreach ($s in $skille) {
    $link = Join-Path $cel $s.Name
    $istnieje = Test-Path -LiteralPath $link

    if ($istnieje) {
        $jestLinkiem = Test-IsReparsePoint $link

        if (-not $overwrite) {
            if ($jestLinkiem) {
                Write-Warning "$($s.Name): already a link in $cel - left untouched (use -Force to replace it)."
            } else {
                Write-Warning "$($s.Name): already exists in $cel - left untouched (use -Force to replace it)."
            }
            continue
        }

        $kopia = "$link.bak-" + (Get-Date -Format 'yyyyMMdd-HHmmss')
        if ($jestLinkiem) {
            # Re-check right before removal. .Delete() removes the link itself.
            # Remove-Item -Recurse could follow it into the target and delete real files.
            if (Test-IsReparsePoint $link) {
                (Get-Item -LiteralPath $link -Force).Delete()
            }
        } else {
            Copy-Item -LiteralPath $link -Destination $kopia -Recurse -Force
            # Never recurse-delete something that is (or became) a link.
            if (Test-IsReparsePoint $link) {
                (Get-Item -LiteralPath $link -Force).Delete()
            } else {
                Remove-Item -LiteralPath $link -Recurse -Force
            }
            Write-Host ("backup  {0,-14} -> {1}" -f $s.Name, $kopia)
        }
    }

    New-Item -ItemType Junction -Path $link -Target $s.FullName | Out-Null
    Write-Host ("linked  {0,-14} -> {1}" -f $s.Name, $s.FullName)
}

# Skills left untouched (no -Force) may still be old and shadow the new ones.
$staleAfter = @()
foreach ($n in $nazwyBrain) {
    if ((Get-GlobalSkillState (Join-Path $cel $n) (Join-Path $zrodlo $n)) -eq 'old') { $staleAfter += $n }
}
Write-ShadowWarning $staleAfter $cel

if (-not $SkipBrainSearch) {
    $crate = Join-Path $klon 'tools\brain-search'
    $cargo = Get-Command cargo -ErrorAction SilentlyContinue
    if (-not (Test-Path -LiteralPath (Join-Path $crate 'Cargo.toml'))) {
        Write-Warning "tools\brain-search not found - brain-search not built."
    } elseif (-not $cargo) {
        Write-Warning "cargo not found - brain-search not built. Install Rust from https://rustup.rs and re-run, or use the skills without search."
    } else {
        Write-Host 'building brain-search (cargo build --release --locked) ...'
        $env:CARGO_BUILD_JOBS = '2'
        & cargo build --release --locked --manifest-path (Join-Path $crate 'Cargo.toml')
        if ($LASTEXITCODE -ne 0) { throw "brain-search build failed (cargo exit code $LASTEXITCODE)." }
        $exe = Join-Path $crate 'target\release\brain-search.exe'
        if (-not (Test-Path -LiteralPath $exe)) { $exe = Join-Path $crate 'target\release\brain-search' }
        if (-not (Test-Path -LiteralPath $exe)) { throw "brain-search binary not found after build." }
        $bin = Join-Path $env:USERPROFILE '.local\bin'
        if (-not (Test-Path -LiteralPath $bin)) { New-Item -ItemType Directory -Path $bin -Force | Out-Null }
        $binCel = Join-Path $bin (Split-Path -Leaf $exe)
        if ((Test-Path -LiteralPath $binCel) -and -not $overwrite) {
            Write-Warning "$binCel already exists - left untouched (use -Force to replace it)."
        } else {
            if ((Test-Path -LiteralPath $binCel) -and (Test-IsReparsePoint $binCel)) {
                throw "$binCel is a link - not replacing it."
            }
            Copy-Item -LiteralPath $exe -Destination $binCel -Force
            Write-Host ("built   {0,-14} -> {1}" -f 'brain-search', $binCel)
            $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
            if (-not $userPath) { $userPath = '' }
            $parts = $userPath.Split(';') | Where-Object { $_ -ne '' }
            if (-not ($parts | Where-Object { $_.TrimEnd('\') -ieq $bin.TrimEnd('\') })) {
                Write-Host "note: $bin is not on your user PATH. Add it to use 'brain-search' by name."
            }
        }
    }
}

if ($staleAfter.Count -gt 0) {
    Write-Warning ("Reminder: old global skills still shadow 1.15.0: {0}. Re-run with -Force (see above)." -f ($staleAfter -join ', '))
}

if ($SkipHooks) { Write-Host "`nHooks left alone (-SkipHooks)."; return }

$skrypty = Join-Path $zrodlo 'brain-ops\scripts'
$hooki = @{
    PreCompact   = @{ plik = 'precompact_checkpoint.py'; matcher = 'manual|auto'; timeout = 20 }
    SessionStart = @{ plik = 'sessionstart_finish_checkpoint.py'; matcher = 'compact'; timeout = 10 }
}

if (Test-Path -LiteralPath $ustawienia) {
    Copy-Item -LiteralPath $ustawienia -Destination "$ustawienia.bak" -Force
    $cfg = Get-Content -LiteralPath $ustawienia -Raw -Encoding UTF8 | ConvertFrom-Json
} else {
    $cfg = [pscustomobject]@{}
}
if (-not $cfg.PSObject.Properties['hooks']) {
    $cfg | Add-Member -NotePropertyName hooks -NotePropertyValue ([pscustomobject]@{})
}

foreach ($ev in $hooki.Keys) {
    $h = $hooki[$ev]
    $sciezka = Join-Path $skrypty $h.plik
    if (-not (Test-Path -LiteralPath $sciezka)) { throw "Missing hook script: $sciezka" }

    $wpis = @(
        [pscustomobject]@{
            matcher = $h.matcher
            hooks   = @([pscustomobject]@{
                    type    = 'command'
                    command = ('python "{0}"' -f $sciezka)
                    timeout = $h.timeout
                })
        })

    if ($cfg.hooks.PSObject.Properties[$ev]) { $cfg.hooks.$ev = $wpis }
    else { $cfg.hooks | Add-Member -NotePropertyName $ev -NotePropertyValue $wpis }
    Write-Host ("hook    {0,-14} -> {1}" -f $ev, $sciezka)
}

# NOT Set-Content -Encoding UTF8: in Windows PowerShell 5.1 that writes a BOM, and a
# BOM makes settings.json unreadable to strict JSON parsers (Python's json.load raises
# on it). Caught by test_hooks.py, which reads the file the same way a tool would.
[System.IO.File]::WriteAllText($ustawienia, ($cfg | ConvertTo-Json -Depth 20),
    (New-Object System.Text.UTF8Encoding($false)))
Write-Host "`nsettings.json updated (backup: $ustawienia.bak)"
Write-Host "Now verify the EFFECT, not that the script ran:"
$test = Join-Path $skrypty 'test_hooks.py'
Write-Host ('    python "{0}"' -f $test)
