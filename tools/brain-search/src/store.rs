//! Plik indeksu: nagłówek, długość i suma kontrolna, potem dane. Każda niezgodność to błąd z nazwą pliku.
use crate::error::{in_file, Result};
use crate::index::{FileEntry, Fragment, Index};
use std::io::Write;
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 8] = b"BRAINS01";
const HEADER_BYTES: usize = 24;
const FILE_NAME: &str = "index.bsr";

pub fn index_path(dir: &Path) -> PathBuf {
    dir.join(FILE_NAME)
}

/// Zapisuje indeks do pliku tymczasowego i podmienia nim stary. Po błędzie stary indeks zostaje.
pub fn save(index: &Index, dir: &Path) -> Result<u64> {
    let target = index_path(dir);
    let failed = |e: std::io::Error| in_file(&target, format!("nie można zapisać indeksu ({e})"));
    let data = encode(index);
    std::fs::create_dir_all(dir).map_err(failed)?;
    let temporary = dir.join(format!("{FILE_NAME}.tmp-{}", std::process::id()));
    let written = std::fs::File::create(&temporary)
        .and_then(|mut f| f.write_all(&data).and_then(|()| f.sync_all()))
        .and_then(|()| std::fs::rename(&temporary, &target));
    if let Err(e) = written {
        // Najważniejszy jest pierwotny błąd zapisu, więc nieudane sprzątanie go nie zastępuje.
        let _ = std::fs::remove_file(&temporary);
        return Err(failed(e));
    }
    Ok(data.len() as u64)
}

pub fn load(dir: &Path, fingerprint: &str) -> Result<Index> {
    let path = index_path(dir);
    let data = std::fs::read(&path)
        .map_err(|e| in_file(&path, format!("nie można odczytać indeksu ({e}); uruchom `brain-search index`")))?;
    let index = decode(&data).ok_or_else(|| in_file(&path, "uszkodzony indeks; uruchom `brain-search index`"))?;
    if index.fingerprint != fingerprint {
        return Err(in_file(&path, "indeks zbudowano z inną konfiguracją; uruchom `brain-search index`"));
    }
    Ok(index)
}

/// FNV-1a po słowach 8-bajtowych: wykrywa przypadkowe uszkodzenia, nie chroni przed celową podmianą.
fn checksum(data: &[u8]) -> u64 {
    data.chunks(8).fold(0xcbf2_9ce4_8422_2325 ^ data.len() as u64, |hash, chunk| {
        let mut word = [0; 8];
        word[..chunk.len()].copy_from_slice(chunk);
        (hash ^ u64::from_le_bytes(word)).wrapping_mul(0x0100_0000_01b3).rotate_left(23)
    })
}

fn put_u32(out: &mut Vec<u8>, n: u32) {
    out.extend_from_slice(&n.to_le_bytes());
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    put_u32(out, s.len() as u32);
    out.extend_from_slice(s.as_bytes());
}

fn put_list(out: &mut Vec<u8>, items: &[String]) {
    put_u32(out, items.len() as u32);
    items.iter().for_each(|i| put_str(out, i));
}

fn encode(index: &Index) -> Vec<u8> {
    let mut body = Vec::new();
    put_str(&mut body, &index.fingerprint);
    put_u32(&mut body, index.files.len() as u32);
    for f in &index.files {
        [&f.path, &f.title, &f.kind, &f.status].into_iter().for_each(|s| put_str(&mut body, s));
        put_list(&mut body, &f.tags);
        put_list(&mut body, &f.links);
    }
    put_u32(&mut body, index.fragments.len() as u32);
    for f in &index.fragments {
        put_u32(&mut body, f.file);
        put_u32(&mut body, f.order);
        put_u32(&mut body, f.length.to_bits());
        put_str(&mut body, &f.text);
    }
    put_u32(&mut body, index.terms.len() as u32);
    for (term, postings) in &index.terms {
        put_str(&mut body, term);
        put_u32(&mut body, postings.len() as u32);
        for (id, count) in postings {
            put_u32(&mut body, *id);
            put_u32(&mut body, count.to_bits());
        }
    }
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&(body.len() as u64).to_le_bytes());
    out.extend_from_slice(&checksum(&body).to_le_bytes());
    out.extend_from_slice(&body);
    out
}

struct Cursor<'a>(&'a [u8]);

impl<'a> Cursor<'a> {
    fn bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, tail) = self.0.split_at_checked(n)?;
        self.0 = tail;
        Some(head)
    }

    fn u32(&mut self) -> Option<u32> {
        self.bytes(4)?.try_into().ok().map(u32::from_le_bytes)
    }

    fn f32(&mut self) -> Option<f32> {
        self.u32().map(f32::from_bits).filter(|x| x.is_finite())
    }

    fn string(&mut self) -> Option<String> {
        let n = self.u32()? as usize;
        std::str::from_utf8(self.bytes(n)?).ok().map(str::to_string)
    }

    /// Czyta licznik i tyle elementów. Pamięć rośnie dopiero z odczytem, więc zły licznik jej nie zajmie.
    fn list<T>(&mut self, mut item: impl FnMut(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        let n = self.u32()?;
        (0..n).map(|_| item(self)).collect()
    }
}

fn decode(data: &[u8]) -> Option<Index> {
    let (header, body) = data.split_at_checked(HEADER_BYTES)?;
    let length = u64::from_le_bytes(header[8..16].try_into().ok()?);
    let sum = u64::from_le_bytes(header[16..24].try_into().ok()?);
    if &header[..8] != MAGIC || length != body.len() as u64 || sum != checksum(body) {
        return None;
    }
    let mut c = Cursor(body);
    let index = Index {
        fingerprint: c.string()?,
        files: c.list(|c| {
            Some(FileEntry {
                path: c.string()?,
                title: c.string()?,
                kind: c.string()?,
                status: c.string()?,
                tags: c.list(Cursor::string)?,
                links: c.list(Cursor::string)?,
            })
        })?,
        fragments: c.list(|c| Some(Fragment { file: c.u32()?, order: c.u32()?, length: c.f32()?, text: c.string()? }))?,
        terms: c.list(|c| Some((c.string()?, c.list(|c| Some((c.u32()?, c.f32()?)))?)))?,
    };
    let fragments = index.fragments.len() as u32;
    let is_consistent = c.0.is_empty()
        && index.fragments.iter().all(|f| (f.file as usize) < index.files.len())
        && index.terms.iter().all(|(_, p)| p.iter().all(|(id, _)| *id < fragments));
    is_consistent.then_some(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Index {
        Index {
            fingerprint: "f".into(),
            files: vec![FileEntry { path: "ą.md".into(), tags: vec!["t".into()], ..FileEntry::default() }],
            fragments: vec![Fragment { file: 0, order: 0, text: "treść".into(), length: 1.5 }],
            terms: vec![("tresc".into(), vec![(0, 1.5)])],
        }
    }

    #[test]
    fn round_trip() {
        assert_eq!(decode(&encode(&sample())), Some(sample()));
    }

    #[test]
    fn every_damaged_byte_and_every_cut_is_detected() {
        let good = encode(&sample());
        for i in 0..good.len() {
            let mut bad = good.clone();
            bad[i] ^= 0x41;
            assert_eq!(decode(&bad), None, "zmieniony bajt {i}");
            assert_eq!(decode(&good[..i]), None, "ucięte do {i}");
        }
    }

    #[test]
    fn reference_outside_the_index_is_detected() {
        let mut broken = sample();
        broken.terms[0].1[0].0 = 9;
        assert_eq!(decode(&encode(&broken)), None);
    }
}
