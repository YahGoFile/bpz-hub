//! Valve's text KeyValues format (libraryfolders.vdf, appmanifest_*.acf,
//! localconfig.vdf). Keys are case-insensitive in Steam, so lookups are too.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Vdf {
    Text(String),
    Block(BTreeMap<String, Vdf>),
}

impl Vdf {
    /// Child by key, ignoring case.
    pub fn get(&self, key: &str) -> Option<&Vdf> {
        match self {
            Vdf::Block(map) => map.get(key).or_else(|| map.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v)),
            Vdf::Text(_) => None,
        }
    }
    /// Follows a path of keys: `root.path(&["AppState", "name"])`.
    pub fn path(&self, keys: &[&str]) -> Option<&Vdf> {
        keys.iter().try_fold(self, |node, key| node.get(key))
    }
    pub fn text(&self) -> Option<&str> {
        match self {
            Vdf::Text(t) => Some(t),
            Vdf::Block(_) => None,
        }
    }
    pub fn str_at(&self, keys: &[&str]) -> Option<&str> {
        self.path(keys).and_then(Vdf::text)
    }
    pub fn num_at(&self, keys: &[&str]) -> Option<i64> {
        self.str_at(keys).and_then(|t| t.trim().parse().ok())
    }
    pub fn entries(&self) -> Vec<(&str, &Vdf)> {
        match self {
            Vdf::Block(map) => map.iter().map(|(k, v)| (k.as_str(), v)).collect(),
            Vdf::Text(_) => Vec::new(),
        }
    }
}

/// Parses the whole file into one block. Damaged input gives what was read so far.
pub fn parse(text: &str) -> Vdf {
    let tokens = tokenize(text);
    let mut pos = 0;
    Vdf::Block(parse_block(&tokens, &mut pos))
}

#[derive(Debug, PartialEq)]
enum Token {
    Str(String),
    Open,
    Close,
}

fn tokenize(text: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                let mut s = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '\\' => match chars.next() {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some(other) => s.push(other),
                            None => {}
                        },
                        '"' => break,
                        other => s.push(other),
                    }
                }
                out.push(Token::Str(s));
            }
            '{' => out.push(Token::Open),
            '}' => out.push(Token::Close),
            '/' if chars.peek() == Some(&'/') => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            c if c.is_whitespace() => {}
            _ => {
                // Unquoted token (rare): read to whitespace.
                let mut s = String::from(c);
                while let Some(&n) = chars.peek() {
                    if n.is_whitespace() || n == '{' || n == '}' || n == '"' {
                        break;
                    }
                    s.push(n);
                    chars.next();
                }
                out.push(Token::Str(s));
            }
        }
    }
    out
}

fn parse_block(tokens: &[Token], pos: &mut usize) -> BTreeMap<String, Vdf> {
    let mut map = BTreeMap::new();
    while *pos < tokens.len() {
        match &tokens[*pos] {
            Token::Close => {
                *pos += 1;
                break;
            }
            Token::Open => *pos += 1,
            Token::Str(key) => {
                *pos += 1;
                match tokens.get(*pos) {
                    Some(Token::Str(value)) => {
                        map.insert(key.clone(), Vdf::Text(value.clone()));
                        *pos += 1;
                    }
                    Some(Token::Open) => {
                        *pos += 1;
                        let child = parse_block(tokens, pos);
                        map.insert(key.clone(), Vdf::Block(child));
                    }
                    _ => break,
                }
            }
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_blocks_escapes_and_case() {
        let v = parse(
            r#"
"libraryfolders"
{
    "0"
    {
        "path"		"C:\\Program Files (x86)\\Steam"
        "apps" { "228980" "123" "1172470" "456" }
    }
    // comment
    "1" { "path" "D:\\SteamLibrary" }
}"#,
        );
        assert_eq!(v.str_at(&["libraryfolders", "0", "path"]), Some("C:\\Program Files (x86)\\Steam"));
        assert_eq!(v.str_at(&["LibraryFolders", "1", "PATH"]), Some("D:\\SteamLibrary"));
        assert_eq!(v.num_at(&["libraryfolders", "0", "apps", "1172470"]), Some(456));
        assert_eq!(v.path(&["libraryfolders"]).unwrap().entries().len(), 2);
    }

    #[test]
    fn damaged_input_does_not_panic() {
        let v = parse(r#""a" { "b" "c" "d" {"#);
        assert_eq!(v.str_at(&["a", "b"]), Some("c"));
    }
}
