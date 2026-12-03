//! Stringified NBT, read and written. The reader takes both 1.7.10's `JsonToNBT` form (lists may index their entries,
//! `[0:"a",1:"b"]`; bare words are strings; `1b`, `2s`, `3L`, `4f`, `5d` suffixes) and today's (quoted keys, typed
//! arrays `[I;1,2]`, `true`/`false`). The writer gives today's form, which the reader reads back.

use mod_api::{Compound, JavaString, Tag};

pub fn parse(text: &str) -> Result<Tag, String> {
    let mut p = P { s: text.chars().collect(), i: 0 };
    p.ws();
    let tag = p.value()?;
    p.ws();
    if p.i < p.s.len() {
        return Err(format!("trailing text at {}", p.i));
    }
    Ok(tag)
}

/// `parse` of a compound.
pub fn parse_compound(text: &str) -> Result<Compound, String> {
    match parse(text)? {
        Tag::Compound(c) => Ok(c),
        _ => Err("not a compound".into()),
    }
}

struct P {
    s: Vec<char>,
    i: usize,
}

impl P {
    fn ws(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_whitespace() {
            self.i += 1;
        }
    }

    fn peek(&self) -> Option<char> {
        self.s.get(self.i).copied()
    }

    fn eat(&mut self, c: char) -> bool {
        self.ws();
        if self.peek() == Some(c) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn value(&mut self) -> Result<Tag, String> {
        self.ws();
        match self.peek() {
            Some('{') => self.compound(),
            Some('[') => self.list(),
            Some('"') | Some('\'') => Ok(Tag::String(JavaString::from(self.quoted()?.as_str()))),
            Some(_) => {
                let word = self.bare();
                if word.is_empty() {
                    return Err(format!("a value expected at {}", self.i));
                }
                Ok(scalar(&word))
            }
            None => Err("unexpected end".into()),
        }
    }

    fn quoted(&mut self) -> Result<String, String> {
        let q = self.s[self.i];
        self.i += 1;
        let mut out = String::new();
        while let Some(c) = self.peek() {
            self.i += 1;
            if c == '\\' {
                let n = self.peek().ok_or("unterminated escape")?;
                self.i += 1;
                match n {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'r' => out.push('\r'),
                    'b' => out.push('\u{8}'),
                    'f' => out.push('\u{c}'),
                    's' => out.push(' '),
                    'u' => {
                        let hex: String = self.s.get(self.i..self.i + 4).ok_or("short \\u")?.iter().collect();
                        self.i += 4;
                        out.push(u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32).ok_or("bad \\u")?);
                    }
                    other => out.push(other),
                }
            } else if c == q {
                return Ok(out);
            } else {
                out.push(c);
            }
        }
        Err("unterminated string".into())
    }

    /// An unquoted word: letters, digits and `_-.+:` (1.7.10's values may hold an id's colon and inner spaces; the
    /// ends are trimmed).
    fn bare(&mut self) -> String {
        let start = self.i;
        while let Some(c) = self.peek() {
            if c == ',' || c == '}' || c == ']' {
                break;
            }
            if !(c.is_alphanumeric() || "_-.+:".contains(c) || c == ' ') {
                break;
            }
            self.i += 1;
        }
        self.s[start..self.i].iter().collect::<String>().trim().to_owned()
    }

    fn key(&mut self) -> Result<String, String> {
        self.ws();
        match self.peek() {
            Some('"') | Some('\'') => self.quoted(),
            _ => {
                let start = self.i;
                while let Some(c) = self.peek() {
                    if c == ':' || c.is_whitespace() || c == ',' || c == '}' {
                        break;
                    }
                    self.i += 1;
                }
                let k: String = self.s[start..self.i].iter().collect();
                if k.is_empty() {
                    return Err(format!("a key expected at {}", self.i));
                }
                Ok(k)
            }
        }
    }

    fn compound(&mut self) -> Result<Tag, String> {
        self.i += 1;
        let mut c = Compound::new();
        if self.eat('}') {
            return Ok(Tag::Compound(c));
        }
        loop {
            let k = self.key()?;
            if !self.eat(':') {
                return Err(format!("':' expected after key {k}"));
            }
            let v = self.value()?;
            c.insert(JavaString::from(k.as_str()), v);
            if self.eat(',') {
                if self.eat('}') {
                    return Ok(Tag::Compound(c));
                }
                continue;
            }
            if self.eat('}') {
                return Ok(Tag::Compound(c));
            }
            return Err(format!("',' or '}}' expected at {}", self.i));
        }
    }

    fn list(&mut self) -> Result<Tag, String> {
        self.i += 1;
        self.ws();
        // A typed array: [B;..], [I;..], [L;..].
        if let (Some(t), Some(';')) = (self.peek(), self.s.get(self.i + 1).copied())
            && "BIL".contains(t)
        {
            self.i += 2;
            let mut vals: Vec<Tag> = Vec::new();
            if !self.eat(']') {
                loop {
                    vals.push(self.value()?);
                    if self.eat(',') {
                        continue;
                    }
                    if self.eat(']') {
                        break;
                    }
                    return Err("',' or ']' expected in an array".into());
                }
            }
            let n = |v: &Tag| -> i64 {
                match v {
                    Tag::Byte(b) => i64::from(*b),
                    Tag::Short(s) => i64::from(*s),
                    Tag::Int(i) => i64::from(*i),
                    Tag::Long(l) => *l,
                    _ => 0,
                }
            };
            return Ok(match t {
                'B' => Tag::ByteArray(vals.iter().map(|v| n(v) as u8).collect()),
                'I' => Tag::IntArray(vals.iter().map(|v| n(v) as i32).collect()),
                _ => Tag::LongArray(vals.iter().map(n).collect()),
            });
        }
        let mut items = Vec::new();
        if self.eat(']') {
            return Ok(Tag::List(items));
        }
        loop {
            self.ws();
            // 1.7.10's indexed entries: `0:"text"`.
            let save = self.i;
            let mut digits = 0;
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.i += 1;
                digits += 1;
            }
            if digits > 0 && self.peek() == Some(':') {
                self.i += 1;
            } else {
                self.i = save;
            }
            items.push(self.value()?);
            if self.eat(',') {
                if self.eat(']') {
                    break;
                }
                continue;
            }
            if self.eat(']') {
                break;
            }
            return Err(format!("',' or ']' expected at {}", self.i));
        }
        Ok(Tag::List(items))
    }
}

/// A bare word's value: a typed number, a boolean, or a string.
fn scalar(w: &str) -> Tag {
    let lower = w.to_ascii_lowercase();
    if lower == "true" {
        return Tag::Byte(1);
    }
    if lower == "false" {
        return Tag::Byte(0);
    }
    let (body, suffix) = match lower.chars().last() {
        Some(c @ ('b' | 's' | 'l' | 'f' | 'd')) if lower.len() > 1 => (&w[..w.len() - 1], Some(c)),
        _ => (w, None),
    };
    match suffix {
        Some('b') => body.parse::<i8>().map(Tag::Byte).unwrap_or_else(|_| string(w)),
        Some('s') => body.parse::<i16>().map(Tag::Short).unwrap_or_else(|_| string(w)),
        Some('l') => body.parse::<i64>().map(Tag::Long).unwrap_or_else(|_| string(w)),
        Some('f') => body.parse::<f32>().map(|f| Tag::Float(f.to_bits())).unwrap_or_else(|_| string(w)),
        Some('d') => body.parse::<f64>().map(|f| Tag::Double(f.to_bits())).unwrap_or_else(|_| string(w)),
        _ => {
            if let Ok(i) = w.parse::<i32>() {
                Tag::Int(i)
            } else if w.contains('.') && w.parse::<f64>().is_ok() {
                Tag::Double(w.parse::<f64>().unwrap_or(0.0).to_bits())
            } else {
                string(w)
            }
        }
    }
}

fn string(w: &str) -> Tag {
    Tag::String(JavaString::from(w))
}

/// Today's SNBT of `tag` (keys quoted when they need it, strings double-quoted).
pub fn write(tag: &Tag) -> String {
    let mut out = String::new();
    write_into(tag, &mut out);
    out
}

fn quote(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            _ => out.push(c),
        }
    }
    out.push('"');
}

fn write_into(tag: &Tag, out: &mut String) {
    match tag {
        Tag::End => {}
        Tag::Byte(b) => out.push_str(&format!("{b}b")),
        Tag::Short(s) => out.push_str(&format!("{s}s")),
        Tag::Int(i) => out.push_str(&i.to_string()),
        Tag::Long(l) => out.push_str(&format!("{l}L")),
        Tag::Float(f) => out.push_str(&format!("{:?}f", f32::from_bits(*f))),
        Tag::Double(d) => out.push_str(&format!("{:?}d", f64::from_bits(*d))),
        Tag::String(s) => quote(&s.to_string_lossy(), out),
        Tag::ByteArray(v) => {
            out.push_str("[B;");
            out.push_str(&v.iter().map(|b| format!("{}b", *b as i8)).collect::<Vec<_>>().join(","));
            out.push(']');
        }
        Tag::IntArray(v) => {
            out.push_str("[I;");
            out.push_str(&v.iter().map(i32::to_string).collect::<Vec<_>>().join(","));
            out.push(']');
        }
        Tag::LongArray(v) => {
            out.push_str("[L;");
            out.push_str(&v.iter().map(|l| format!("{l}L")).collect::<Vec<_>>().join(","));
            out.push(']');
        }
        Tag::List(items) => {
            out.push('[');
            for (i, t) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_into(t, out);
            }
            out.push(']');
        }
        Tag::Compound(c) => {
            out.push('{');
            // A stable order, so a file written twice reads the same.
            let mut keys: Vec<String> = c.keys().map(|k| k.to_string_lossy()).collect();
            keys.sort();
            for (i, k) in keys.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                if !k.is_empty() && k.chars().all(|ch| ch.is_ascii_alphanumeric() || "_-.+".contains(ch)) {
                    out.push_str(k);
                } else {
                    quote(k, out);
                }
                out.push(':');
                if let Some(v) = c.get(&JavaString::from(k.as_str())) {
                    write_into(v, out);
                }
            }
            out.push('}');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(t: &Tag, k: &str) -> String {
        match t.get(k) {
            Some(Tag::String(v)) => v.to_string_lossy(),
            other => panic!("{k}: {other:?}"),
        }
    }

    #[test]
    fn legacy_forms() {
        let t = parse("{display:{Name:\"Nemo\",Lore:[0:\"Looks like you found him\"]}}").unwrap();
        let d = t.get("display").unwrap();
        assert_eq!(s(d, "Name"), "Nemo");
        match d.get("Lore") {
            Some(Tag::List(l)) => assert_eq!(l.len(), 1),
            other => panic!("{other:?}"),
        }
        let e = parse("{ench:[0:{id:35s,lvl:3s}],RepairCost:2}").unwrap();
        match e.get("ench") {
            Some(Tag::List(l)) => assert_eq!(l[0].get("id"), Some(&Tag::Short(35))),
            other => panic!("{other:?}"),
        }
        assert_eq!(e.get("RepairCost"), Some(&Tag::Int(2)));
        let w = parse("{track:minecraft:rail, speed:1.5d, n:3b}").unwrap();
        assert_eq!(s(&w, "track"), "minecraft:rail");
        assert_eq!(w.get("n"), Some(&Tag::Byte(3)));
        let words = parse("{FarmBlock:dirt,lvl:5}").unwrap();
        assert_eq!(s(&words, "FarmBlock"), "dirt");
    }

    #[test]
    fn modern_forms() {
        let t = parse("{\"minecraft:custom_name\":\"Hi\",\"a b\":[I;1,2,3],f:1.5f,flag:true}").unwrap();
        assert_eq!(s(&t, "minecraft:custom_name"), "Hi");
        assert_eq!(t.get("a b"), Some(&Tag::IntArray(vec![1, 2, 3])));
        assert_eq!(t.get("flag"), Some(&Tag::Byte(1)));
        let again = parse(&write(&t)).unwrap();
        assert_eq!(again, t);
    }

    #[test]
    fn broken() {
        assert!(parse("{a:").is_err());
        assert!(parse("{a:1}x").is_err());
        assert!(parse("\"open").is_err());
    }
}
