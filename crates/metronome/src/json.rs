// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::iter::Peekable;
use std::str::Chars;

// What `cargo metadata` prints, as far as a rule needs it: a number, `true`, `false` and `null` are all `Other`.
#[derive(Debug, PartialEq)]
pub(crate) enum Json {
    Text(String),
    List(Vec<Json>),
    Table(Vec<(String, Json)>),
    Other,
}

impl Json {
    pub(crate) fn read(text: &str) -> Option<Json> {
        let mut rest = text.chars().peekable();
        let read = value(&mut rest)?;
        (next(&mut rest).is_none()).then_some(read)
    }

    pub(crate) fn at(&self, key: &str) -> &Json {
        let Json::Table(rows) = self else { return &Json::Other };
        rows.iter().find(|(name, _)| name == key).map_or(&Json::Other, |(_, value)| value)
    }

    pub(crate) fn list(&self) -> &[Json] {
        if let Json::List(items) = self { items } else { &[] }
    }

    pub(crate) fn text(&self) -> Option<&str> {
        if let Json::Text(text) = self { Some(text) } else { None }
    }
}

fn next(rest: &mut Peekable<Chars>) -> Option<char> {
    while rest.next_if(char::is_ascii_whitespace).is_some() {}
    rest.peek().copied()
}

fn value(rest: &mut Peekable<Chars>) -> Option<Json> {
    match next(rest)? {
        '"' => text(rest).map(Json::Text),
        '[' => items(rest, ']', value).map(Json::List),
        '{' => items(rest, '}', |rest| {
            let key = text(rest)?;
            (next(rest)? == ':').then(|| rest.next())?;
            Some((key, value(rest)?))
        }).map(Json::Table),
        _ => {
            let mut word = false;
            while rest.next_if(|c| c.is_ascii_alphanumeric() || "+-.".contains(*c)).is_some() {
                word = true;
            }
            word.then_some(Json::Other)
        }
    }
}

fn items<T>(rest: &mut Peekable<Chars>, end: char, item: impl Fn(&mut Peekable<Chars>) -> Option<T>) -> Option<Vec<T>> {
    let mut out = Vec::new();
    rest.next();
    while next(rest)? != end {
        if !out.is_empty() {
            (rest.next()? == ',').then(|| next(rest))?;
        }
        out.push(item(rest)?);
    }
    rest.next();
    Some(out)
}

fn text(rest: &mut Peekable<Chars>) -> Option<String> {
    let mut out = Vec::new();
    (next(rest)? == '"').then(|| rest.next())?;
    loop {
        let c = match rest.next()? {
            '"' => return String::from_utf16(&out).ok(),
            '\\' => match rest.next()? {
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                'b' => '\u{8}',
                'f' => '\u{c}',
                'u' => {
                    let digits: String = rest.by_ref().take(4).collect();
                    out.push(u16::from_str_radix(&digits, 16).ok()?);
                    continue;
                }
                same => same,
            },
            c => c,
        };
        out.extend_from_slice(c.encode_utf16(&mut [0; 2]));
    }
}

#[cfg(test)]
mod tests {
    use super::Json;

    #[test]
    fn json_is_read_with_its_escapes_and_its_nesting() {
        let read = Json::read(r#" {"a": "C:\\a\t\u00e9\ud83d\ude00é\"", "b": [], "c": {"d": [1, -2.5e3, true, null, "x"]}} "#).unwrap();
        assert_eq!(read.at("a").text(), Some("C:\\a\té😀é\""));
        assert_eq!((read.at("b").list(), read.at("gone")), (&[][..], &Json::Other));
        let d = read.at("c").at("d").list();
        assert_eq!((d.len(), &d[1], d[4].text()), (5, &Json::Other, Some("x")));
    }

    #[test]
    fn what_is_no_json_is_refused() {
        for text in ["", "{", "[1 2]", "[1,]", "{\"a\" 1}", "\"a", "[] []", "\"\\ud800\""] {
            assert_eq!(Json::read(text), None, "{text}");
        }
    }
}
