//! The settings files of `phs serve` (`/etc/phs/phs.toml`, `/etc/phs/sites/*.toml`) and the
//! `phsa.toml` inside a `.phsa`: the part of TOML 1.0 they use. One `key = value` a line, a value
//! a "string" (with \" \\ \n \t \uXXXX), a whole number or true/false; `#` starts a comment.
//! Anything else is refused with its line, so a mistake is never taken as something else.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Str(String),
    Int(i64),
    Bool(bool),
}

#[derive(Debug, Clone, Default)]
pub struct Conf {
    pub values: BTreeMap<String, Value>,
    /// Where the settings came from, for messages.
    pub file: String,
}

impl Conf {
    pub fn parse(text: &str, file: &str) -> Result<Conf, String> {
        let mut values = BTreeMap::new();
        for (n, line) in text.lines().enumerate() {
            let at = || format!("{file}:{}", n + 1);
            let line = strip_comment(line).trim();
            if line.is_empty() {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                return Err(format!("{}: ต้องเป็น ชื่อ = ค่า / expected key = value", at()));
            };
            let key = key.trim();
            if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
                return Err(format!("{}: ชื่อ {key:?} ใช้ไม่ได้ / bad key", at()));
            }
            let value = parse_value(value.trim()).ok_or_else(|| format!("{}: ค่าของ {key} ใช้ไม่ได้ (\"ข้อความ\", ตัวเลข, true, false) / bad value", at()))?;
            if values.insert(key.to_string(), value).is_some() {
                return Err(format!("{}: {key} ซ้ำ / {key} given twice", at()));
            }
        }
        Ok(Conf { values, file: file.to_string() })
    }

    pub fn str(&self, key: &str) -> Result<Option<String>, String> {
        match self.values.get(key) {
            None => Ok(None),
            Some(Value::Str(s)) => Ok(Some(s.clone())),
            Some(_) => Err(format!("{}: {key} ต้องเป็นข้อความในเครื่องหมายคำพูด / {key} must be a \"string\"", self.file)),
        }
    }

    pub fn int(&self, key: &str) -> Result<Option<i64>, String> {
        match self.values.get(key) {
            None => Ok(None),
            Some(Value::Int(n)) => Ok(Some(*n)),
            Some(_) => Err(format!("{}: {key} ต้องเป็นตัวเลข / {key} must be a number", self.file)),
        }
    }

    pub fn bool(&self, key: &str) -> Result<Option<bool>, String> {
        match self.values.get(key) {
            None => Ok(None),
            Some(Value::Bool(b)) => Ok(Some(*b)),
            Some(_) => Err(format!("{}: {key} ต้องเป็น true หรือ false / {key} must be true or false", self.file)),
        }
    }

    /// Keys not in `known`: a misspelt setting is said, not passed over.
    pub fn unknown(&self, known: &[&str]) -> Vec<String> {
        self.values.keys().filter(|k| !known.contains(&k.as_str())).cloned().collect()
    }
}

/// A `#` outside a string starts a comment.
fn strip_comment(line: &str) -> &str {
    let mut in_str = false;
    let mut escaped = false;
    for (i, c) in line.char_indices() {
        match c {
            '\\' if in_str && !escaped => {
                escaped = true;
                continue;
            }
            '"' if !escaped => in_str = !in_str,
            '#' if !in_str => return &line[..i],
            _ => {}
        }
        escaped = false;
    }
    line
}

fn parse_value(v: &str) -> Option<Value> {
    match v {
        "true" => return Some(Value::Bool(true)),
        "false" => return Some(Value::Bool(false)),
        _ => {}
    }
    if let Some(inner) = v.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
        let mut out = String::new();
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            match c {
                '"' => return None,
                '\\' => match chars.next()? {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'u' => {
                        let hex: String = (0..4).filter_map(|_| chars.next()).collect();
                        out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                    }
                    _ => return None,
                },
                c if (c as u32) < 0x20 => return None,
                c => out.push(c),
            }
        }
        return Some(Value::Str(out));
    }
    let digits = v.replace('_', "");
    digits.parse::<i64>().ok().map(Value::Int)
}

/// A string written for a settings file.
pub fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_sites_write() {
        let c = Conf::parse(
            "# ร้านไผ่\nname = \"ร้านไผ่\"   # ชื่อ\nlisten = \"127.0.0.1:9001\"\nthreads = 8\nfastcgi = true\nnote = \"a # in \\\"quotes\\\" \\u0e44\"\nbig = 1_000\n",
            "x.toml",
        )
        .unwrap();
        assert_eq!(c.str("name").unwrap().unwrap(), "ร้านไผ่");
        assert_eq!(c.int("threads").unwrap(), Some(8));
        assert_eq!(c.int("big").unwrap(), Some(1000));
        assert_eq!(c.bool("fastcgi").unwrap(), Some(true));
        assert_eq!(c.str("note").unwrap().unwrap(), "a # in \"quotes\" ไ");
        assert!(c.int("name").is_err() && c.str("threads").is_err());
        assert_eq!(c.unknown(&["name", "listen", "threads", "fastcgi", "note"]), vec!["big".to_string()]);
        let back = Conf::parse(&format!("v = {}", quote("ก\"\\\n\u{1}")), "q").unwrap();
        assert_eq!(back.str("v").unwrap().unwrap(), "ก\"\\\n\u{1}");
    }

    #[test]
    fn refuses_with_the_line() {
        for (bad, line) in [("a = 1\nb\n", 2), ("a = 'x'", 1), ("a = \"x", 1), ("a = 1\na = 2", 2), ("a b = 1", 1), ("a = \"\\q\"", 1), ("a = [1]", 1), ("x = \"a\"b\"", 1)] {
            let e = Conf::parse(bad, "f.toml").unwrap_err();
            assert!(e.starts_with(&format!("f.toml:{line}:")), "{bad:?} -> {e}");
        }
    }
}
