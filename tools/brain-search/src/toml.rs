//! Ścisły podzbiór TOML: sekcje `[a]`, klucze proste, napisy, liczby, wartości logiczne i tablice napisów.
//! Czego podzbiór nie zna, to jest błąd z numerem linii, nigdy pominięcie.
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    List(Vec<String>),
}

/// Klucz sprzed pierwszej sekcji ma pustą nazwę sekcji.
pub type Table = BTreeMap<(String, String), Value>;

struct Parser {
    chars: Vec<char>,
    pos: usize,
    line: usize,
}

type Res<T> = std::result::Result<T, String>;

/// Zwraca wartości oraz listę sekcji (także pustych).
pub fn parse(text: &str) -> Res<(Table, Vec<String>)> {
    let mut p = Parser { chars: text.replace("\r\n", "\n").chars().collect(), pos: 0, line: 1 };
    let mut table = Table::new();
    let mut sections: Vec<String> = Vec::new();
    let mut section = String::new();
    loop {
        p.skip_blank();
        let Some(c) = p.peek() else { return Ok((table, sections)) };
        if c == '[' {
            p.next();
            p.skip_spaces();
            section = p.key()?;
            p.skip_spaces();
            p.expect(']')?;
            p.end_of_line()?;
            if sections.contains(&section) {
                return Err(p.error(&format!("powtórzona sekcja [{section}]")));
            }
            sections.push(section.clone());
            continue;
        }
        let key = p.key()?;
        p.skip_spaces();
        p.expect('=')?;
        p.skip_spaces();
        let value = p.value()?;
        if table.insert((section.clone(), key.clone()), value).is_some() {
            return Err(p.error(&format!("powtórzony klucz `{key}`")));
        }
        p.end_of_line()?;
    }
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
        }
        Some(c)
    }

    fn error(&self, message: &str) -> String {
        format!("linia {}: {}", self.line, message)
    }

    fn expect(&mut self, wanted: char) -> Res<()> {
        if self.peek() == Some(wanted) {
            self.next();
            return Ok(());
        }
        Err(self.error(&format!("oczekiwano `{wanted}`")))
    }

    fn skip_spaces(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t')) {
            self.next();
        }
    }

    fn skip_comment(&mut self) {
        if self.peek() == Some('#') {
            while !matches!(self.peek(), None | Some('\n')) {
                self.next();
            }
        }
    }

    /// Pomija białe znaki, puste linie i komentarze.
    fn skip_blank(&mut self) {
        loop {
            self.skip_spaces();
            self.skip_comment();
            if self.peek() != Some('\n') {
                return;
            }
            self.next();
        }
    }

    fn end_of_line(&mut self) -> Res<()> {
        self.skip_spaces();
        self.skip_comment();
        match self.peek() {
            None => Ok(()),
            Some('\n') => {
                self.next();
                Ok(())
            }
            Some(_) => Err(self.error("nieoczekiwany tekst na końcu linii")),
        }
    }

    fn take_while(&mut self, accept: impl Fn(char) -> bool) -> String {
        let mut out = String::new();
        while let Some(c) = self.peek().filter(|&c| accept(c)) {
            out.push(c);
            self.next();
        }
        out
    }

    fn key(&mut self) -> Res<String> {
        let key = self.take_while(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if key.is_empty() {
            return Err(self.error("oczekiwano nazwy klucza lub sekcji"));
        }
        Ok(key)
    }

    fn value(&mut self) -> Res<Value> {
        match self.peek() {
            Some('"' | '\'') => self.string().map(Value::Str),
            Some('[') => self.list(),
            Some(c) if c != '\n' && c != '#' => self.scalar(),
            _ => Err(self.error("brak wartości")),
        }
    }

    fn scalar(&mut self) -> Res<Value> {
        let word = self.take_while(|c| !c.is_whitespace() && c != '#' && c != ',' && c != ']');
        match word.as_str() {
            "true" => return Ok(Value::Bool(true)),
            "false" => return Ok(Value::Bool(false)),
            _ => {}
        }
        let is_number = word.starts_with(|c: char| c.is_ascii_digit() || c == '-')
            && word.ends_with(|c: char| c.is_ascii_digit())
            && !word.contains("..");
        if is_number {
            if let Ok(n) = word.parse::<i64>() {
                return Ok(Value::Int(n));
            }
            if let Some(x) = word.parse::<f64>().ok().filter(|x| x.is_finite()) {
                return Ok(Value::Float(x));
            }
        }
        Err(self.error(&format!("nieprawidłowa wartość `{word}`")))
    }

    fn string(&mut self) -> Res<String> {
        let quote = self.next().unwrap_or('"');
        let mut out = String::new();
        loop {
            match self.peek() {
                None | Some('\n') => return Err(self.error("niezamknięty napis")),
                Some(c) if c == quote => {
                    self.next();
                    return Ok(out);
                }
                Some('\\') if quote == '"' => {
                    self.next();
                    out.push(match self.peek() {
                        Some('n') => '\n',
                        Some('t') => '\t',
                        Some(c @ ('"' | '\\')) => c,
                        _ => return Err(self.error("nieobsługiwana sekwencja po `\\`")),
                    });
                    self.next();
                }
                Some(c) => {
                    out.push(c);
                    self.next();
                }
            }
        }
    }

    fn list(&mut self) -> Res<Value> {
        self.expect('[')?;
        let mut items = Vec::new();
        loop {
            self.skip_blank();
            match self.peek() {
                Some(']') => {
                    self.next();
                    return Ok(Value::List(items));
                }
                Some('"' | '\'') => items.push(self.string()?),
                None => return Err(self.error("niezamknięta tablica")),
                Some(_) => return Err(self.error("tablica może zawierać tylko napisy")),
            }
            self.skip_blank();
            match self.peek() {
                Some(',') => {
                    self.next();
                }
                Some(']') => {}
                _ => return Err(self.error("w tablicy oczekiwano `,` albo `]`")),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get(text: &str, section: &str, key: &str) -> Value {
        parse(text).unwrap().0[&(section.to_string(), key.to_string())].clone()
    }

    #[test]
    fn reads_supported_values() {
        let text = "a = 2 # komentarz\nb = -0.5\n[s]\nc = \"x # \\\"y\\\"\"\nd = true\ne = [\n 'p', # jeden\n \"q\",\n]\n";
        assert_eq!(get(text, "", "a"), Value::Int(2));
        assert_eq!(get(text, "", "b"), Value::Float(-0.5));
        assert_eq!(get(text, "s", "c"), Value::Str("x # \"y\"".into()));
        assert_eq!(get(text, "s", "d"), Value::Bool(true));
        assert_eq!(get(text, "s", "e"), Value::List(vec!["p".into(), "q".into()]));
    }

    #[test]
    fn rejects_everything_outside_the_subset() {
        for bad in [
            "k1 =\n", "k1", "= 1", "a = 1\na = 2", "[s]\n[s]\n", "[s\na=1", "a = \"x", "a = [\"x\"", "a = [\"x\" \"y\"]",
            "a = [1]", "a = nan", "a = inf", "a = 1 2", "a = abc", "a.b = 1", "a = \"\\q\"", "a = 1.", "[[s]]",
        ] {
            assert!(parse(bad).is_err(), "powinno być błędem: {bad:?}");
        }
    }

    #[test]
    fn error_names_the_line() {
        assert!(parse("a = 1\nb =\n").unwrap_err().starts_with("linia 2"));
    }
}
