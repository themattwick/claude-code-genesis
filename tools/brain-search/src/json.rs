//! Mały, ścisły odczyt JSON (dla `bench`) i zapis napisów.
use std::collections::BTreeMap;

const MAX_DEPTH: usize = 64;

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    /// Liczba w zapisie źródłowym, żeby nie zmieniać identyfikatorów.
    Number(String),
    Str(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

pub fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn parse(text: &str) -> Result<Json, String> {
    let mut p = Parser { text, pos: 0 };
    let value = p.value(0)?;
    p.skip_spaces();
    if p.pos != text.len() {
        return Err(p.error("zbędny tekst po wartości"));
    }
    Ok(value)
}

struct Parser<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.pos..]
    }

    fn error(&self, message: &str) -> String {
        format!("nieprawidłowy JSON, bajt {}: {}", self.pos, message)
    }

    fn skip_spaces(&mut self) {
        let rest = self.rest();
        self.pos += rest.len() - rest.trim_start_matches([' ', '\t', '\n', '\r']).len();
    }

    fn accept(&mut self, token: &str) -> bool {
        let found = self.rest().starts_with(token);
        if found {
            self.pos += token.len();
        }
        found
    }

    fn value(&mut self, depth: usize) -> Result<Json, String> {
        if depth > MAX_DEPTH {
            return Err(self.error("zbyt głębokie zagnieżdżenie"));
        }
        self.skip_spaces();
        match self.rest().chars().next() {
            Some('"') => self.string().map(Json::Str),
            Some('{') => self.object(depth),
            Some('[') => self.array(depth),
            Some('-' | '0'..='9') => self.number(),
            _ if self.accept("true") => Ok(Json::Bool(true)),
            _ if self.accept("false") => Ok(Json::Bool(false)),
            _ if self.accept("null") => Ok(Json::Null),
            _ => Err(self.error("oczekiwano wartości")),
        }
    }

    fn number(&mut self) -> Result<Json, String> {
        let rest = self.rest();
        let end = rest.find(|c: char| !matches!(c, '0'..='9' | '-' | '+' | '.' | 'e' | 'E')).unwrap_or(rest.len());
        let digits = &rest[..end];
        if digits.parse::<f64>().is_err() {
            return Err(self.error("nieprawidłowa liczba"));
        }
        self.pos += end;
        Ok(Json::Number(digits.to_string()))
    }

    fn array(&mut self, depth: usize) -> Result<Json, String> {
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_spaces();
        if self.accept("]") {
            return Ok(Json::Array(items));
        }
        loop {
            items.push(self.value(depth + 1)?);
            self.skip_spaces();
            if self.accept("]") {
                return Ok(Json::Array(items));
            }
            if !self.accept(",") {
                return Err(self.error("oczekiwano `,` albo `]`"));
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<Json, String> {
        self.pos += 1;
        let mut fields = BTreeMap::new();
        self.skip_spaces();
        if self.accept("}") {
            return Ok(Json::Object(fields));
        }
        loop {
            self.skip_spaces();
            if !self.rest().starts_with('"') {
                return Err(self.error("oczekiwano nazwy pola"));
            }
            let key = self.string()?;
            self.skip_spaces();
            if !self.accept(":") {
                return Err(self.error("oczekiwano `:`"));
            }
            fields.insert(key, self.value(depth + 1)?);
            self.skip_spaces();
            if self.accept("}") {
                return Ok(Json::Object(fields));
            }
            if !self.accept(",") {
                return Err(self.error("oczekiwano `,` albo `}`"));
            }
        }
    }

    fn string(&mut self) -> Result<String, String> {
        self.pos += 1;
        let mut out = String::new();
        loop {
            let rest = self.rest();
            let end = rest.find(['"', '\\']).ok_or_else(|| self.error("niezamknięty napis"))?;
            out.push_str(&rest[..end]);
            self.pos += end;
            if self.accept("\"") {
                return Ok(out);
            }
            self.pos += 1;
            let escape = self.rest().chars().next().ok_or_else(|| self.error("niezamknięty napis"))?;
            self.pos += escape.len_utf8();
            out.push(match escape {
                '"' | '\\' | '/' => escape,
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                'b' => '\u{8}',
                'f' => '\u{c}',
                'u' => self.unicode_escape()?,
                _ => return Err(self.error("nieznana sekwencja po `\\`")),
            });
        }
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let digits = self.rest().get(..4).filter(|h| h.bytes().all(|b| b.is_ascii_hexdigit()));
        let code = digits.and_then(|h| u32::from_str_radix(h, 16).ok()).ok_or_else(|| self.error("nieprawidłowe `\\u`"))?;
        self.pos += 4;
        Ok(code)
    }

    /// Samotny surogat zamienia na U+FFFD, bo nie ma odpowiednika w UTF-8.
    fn unicode_escape(&mut self) -> Result<char, String> {
        let high = self.hex4()?;
        if !(0xD800..0xDC00).contains(&high) {
            return Ok(char::from_u32(high).unwrap_or('\u{fffd}'));
        }
        let after_high = self.pos;
        if self.accept("\\u") {
            let low = self.hex4()?;
            if (0xDC00..0xE000).contains(&low) {
                let code = 0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00);
                return Ok(char::from_u32(code).unwrap_or('\u{fffd}'));
            }
            self.pos = after_high;
        }
        Ok('\u{fffd}')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_text() {
        let text = "ąę \"cudzysłów\" \\ \n\t\u{1} 🧩";
        assert_eq!(parse(&quote(text)).unwrap(), Json::Str(text.into()));
        assert_eq!(parse("\"\\ud83e\\udde9\"").unwrap(), Json::Str("🧩".into()));
    }

    #[test]
    fn field_name_inside_a_value_is_not_a_field() {
        let Json::Object(o) = parse(r#"{"txt": "\"path\": \"zly\"", "path": "dobry", "id": 7}"#).unwrap() else { panic!() };
        assert_eq!(o["path"], Json::Str("dobry".into()));
        assert_eq!(o["id"], Json::Number("7".into()));
    }

    #[test]
    fn rejects_damaged_json() {
        for bad in ["", "{", "{\"a\":1", "{\"a\" 1}", "[1,]", "\"x", "\"\\u12", "{} x", "nul", "\"\\q\""] {
            assert!(parse(bad).is_err(), "powinno być błędem: {bad:?}");
        }
        assert!(parse(&"[".repeat(100_000)).is_err());
    }
}
