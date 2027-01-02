// Pure-Rust Valve Data Format (VDF / KeyValues) parser & serializer.
// Supports Steam `libraryfolders.vdf`, CS:GO `video.txt`/`videodefaults.txt`, and CS2 `cs2_video.txt`.

use std::collections::BTreeMap;
use thiserror::Error;

/// Ordered VDF key-value map preserving deterministic serialization.
/// We also keep insertion order via a `Vec<(String, VdfValue)>` wrapper to preserve key ordering
/// when editing Valve config files (`video.txt`, `cs2_video.txt`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VdfObject {
    entries: Vec<(String, VdfValue)>,
}

/// A parsed VDF node: either a scalar string or a nested block object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VdfValue {
    String(String),
    Object(VdfObject),
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum VdfError {
    #[error("VDF parse error at byte {offset}: {message}")]
    Parse { offset: usize, message: String },
}

impl VdfObject {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &VdfValue)> {
        self.entries.iter().map(|(k, v)| (k.as_str(), v))
    }

    pub fn get(&self, key: &str) -> Option<&VdfValue> {
        self.entries
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    pub fn get_case_insensitive(&self, key: &str) -> Option<&VdfValue> {
        self.entries
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v)
    }

    pub fn get_str(&self, key: &str) -> Option<&str> {
        match self.get(key)? {
            VdfValue::String(s) => Some(s.as_str()),
            VdfValue::Object(_) => None,
        }
    }

    pub fn get_str_case_insensitive(&self, key: &str) -> Option<&str> {
        match self.get_case_insensitive(key)? {
            VdfValue::String(s) => Some(s.as_str()),
            VdfValue::Object(_) => None,
        }
    }

    pub fn get_object(&self, key: &str) -> Option<&VdfObject> {
        match self.get(key)? {
            VdfValue::Object(obj) => Some(obj),
            VdfValue::String(_) => None,
        }
    }

    pub fn get_object_case_insensitive(&self, key: &str) -> Option<&VdfObject> {
        match self.get_case_insensitive(key)? {
            VdfValue::Object(obj) => Some(obj),
            VdfValue::String(_) => None,
        }
    }

    pub fn get_object_mut(&mut self, key: &str) -> Option<&mut VdfObject> {
        self.entries
            .iter_mut()
            .find(|(k, _)| k == key)
            .and_then(|(_, v)| match v {
                VdfValue::Object(obj) => Some(obj),
                VdfValue::String(_) => None,
            })
    }

    pub fn ensure_object_mut(&mut self, key: &str) -> &mut VdfObject {
        if let Some(pos) = self.entries.iter().position(|(k, _)| k == key) {
            if !matches!(self.entries[pos].1, VdfValue::Object(_)) {
                self.entries[pos].1 = VdfValue::Object(VdfObject::new());
            }
            match &mut self.entries[pos].1 {
                VdfValue::Object(obj) => obj,
                _ => unreachable!(),
            }
        } else {
            self.entries
                .push((key.to_string(), VdfValue::Object(VdfObject::new())));
            match &mut self.entries.last_mut().unwrap().1 {
                VdfValue::Object(obj) => obj,
                _ => unreachable!(),
            }
        }
    }

    pub fn set(&mut self, key: impl Into<String>, value: VdfValue) {
        let key = key.into();
        if let Some(existing) = self.entries.iter_mut().find(|(k, _)| *k == key) {
            existing.1 = value;
        } else {
            self.entries.push((key, value));
        }
    }

    pub fn set_str(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.set(key, VdfValue::String(value.into()));
    }

    pub fn to_string_map(&self) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        for (k, v) in &self.entries {
            if let VdfValue::String(s) = v {
                out.insert(k.clone(), s.clone());
            }
        }
        out
    }
}

struct VdfParser<'a> {
    input: &'a str,
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> VdfParser<'a> {
    fn new(input: &'a str) -> Self {
        let mut pos = 0;
        // Skip optional UTF-8 BOM
        if input.as_bytes().starts_with(&[0xEF, 0xBB, 0xBF]) {
            pos = 3;
        }
        Self {
            input,
            bytes: input.as_bytes(),
            pos,
        }
    }

    fn skip_ws_and_comments(&mut self) {
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b.is_ascii_whitespace() {
                self.pos += 1;
            } else if b == b'/' && self.pos + 1 < self.bytes.len() && self.bytes[self.pos + 1] == b'/' {
                self.pos += 2;
                while self.pos < self.bytes.len() && self.bytes[self.pos] != b'\n' {
                    self.pos += 1;
                }
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_token(&mut self) -> Result<String, VdfError> {
        self.skip_ws_and_comments();
        let start = self.pos;
        match self.peek() {
            Some(b'"') => self.parse_quoted_string(),
            Some(b'{') | Some(b'}') | None => Err(VdfError::Parse {
                offset: start,
                message: "expected string token".to_string(),
            }),
            Some(_) => {
                let token_start = self.pos;
                while let Some(b) = self.peek() {
                    if b.is_ascii_whitespace() || b == b'{' || b == b'}' || b == b'"' {
                        break;
                    }
                    self.pos += 1;
                }
                Ok(self.input[token_start..self.pos].to_string())
            }
        }
    }

    fn parse_quoted_string(&mut self) -> Result<String, VdfError> {
        let open_pos = self.pos;
        self.pos += 1; // skip opening '"'
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Ok(out);
            }
            if b == b'\\' && self.pos + 1 < self.bytes.len() {
                let next = self.bytes[self.pos + 1];
                match next {
                    b'"' => {
                        out.push('"');
                        self.pos += 2;
                        continue;
                    }
                    b'\\' => {
                        out.push('\\');
                        self.pos += 2;
                        continue;
                    }
                    b'n' => {
                        out.push('\n');
                        self.pos += 2;
                        continue;
                    }
                    b't' => {
                        out.push('\t');
                        self.pos += 2;
                        continue;
                    }
                    _ => {
                        // Preserve single backslash for unescaped Windows paths if present
                        out.push('\\');
                        self.pos += 1;
                        continue;
                    }
                }
            }
            let ch = self.input[self.pos..].chars().next().unwrap();
            out.push(ch);
            self.pos += ch.len_utf8();
        }
        Err(VdfError::Parse {
            offset: open_pos,
            message: "unterminated quoted string".to_string(),
        })
    }

    fn parse_object_contents(&mut self, expect_closing_brace: bool) -> Result<VdfObject, VdfError> {
        let mut obj = VdfObject::new();
        loop {
            self.skip_ws_and_comments();
            match self.peek() {
                None => {
                    if expect_closing_brace {
                        return Err(VdfError::Parse {
                            offset: self.pos,
                            message: "unexpected EOF waiting for '}'".to_string(),
                        });
                    }
                    break;
                }
                Some(b'}') => {
                    if !expect_closing_brace {
                        return Err(VdfError::Parse {
                            offset: self.pos,
                            message: "unexpected '}' at top level".to_string(),
                        });
                    }
                    self.pos += 1;
                    break;
                }
                Some(_) => {
                    let key = self.parse_token()?;
                    self.skip_ws_and_comments();
                    match self.peek() {
                        Some(b'{') => {
                            self.pos += 1;
                            let nested = self.parse_object_contents(true)?;
                            obj.set(key, VdfValue::Object(nested));
                        }
                        Some(_) => {
                            let val = self.parse_token()?;
                            // Skip optional platform conditional tag like [$WIN32]
                            self.skip_ws_and_comments();
                            if self.peek() == Some(b'[') {
                                while let Some(b) = self.peek() {
                                    self.pos += 1;
                                    if b == b']' {
                                        break;
                                    }
                                }
                            }
                            obj.set(key, VdfValue::String(val));
                        }
                        None => {
                            return Err(VdfError::Parse {
                                offset: self.pos,
                                message: format!("missing value for key '{key}'"),
                            });
                        }
                    }
                }
            }
        }
        Ok(obj)
    }
}

/// Parses a Valve Data Format (VDF) text document into a [`VdfObject`].
pub fn parse_vdf(input: &str) -> Result<VdfObject, VdfError> {
    let mut parser = VdfParser::new(input);
    parser.parse_object_contents(false)
}

fn escape_vdf_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

fn write_vdf_object(obj: &VdfObject, indent: &str, depth: usize, out: &mut String) {
    let pad = indent.repeat(depth);
    for (key, value) in obj.iter() {
        match value {
            VdfValue::String(val) => {
                out.push_str(&pad);
                out.push('"');
                out.push_str(&escape_vdf_string(key));
                out.push('"');
                out.push_str("\t\t");
                out.push('"');
                out.push_str(&escape_vdf_string(val));
                out.push_str("\"\n");
            }
            VdfValue::Object(child) => {
                out.push_str(&pad);
                out.push('"');
                out.push_str(&escape_vdf_string(key));
                out.push_str("\"\n");
                out.push_str(&pad);
                out.push_str("{\n");
                write_vdf_object(child, indent, depth + 1, out);
                out.push_str(&pad);
                out.push_str("}\n");
            }
        }
    }
}

/// Serializes a [`VdfObject`] back to pretty-printed Valve VDF text.
pub fn stringify_vdf(obj: &VdfObject, indent: &str) -> String {
    let mut out = String::new();
    write_vdf_object(obj, indent, 0, &mut out);
    out
}

/// Parsed entry from Steam's `steamapps/libraryfolders.vdf`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamLibraryFolder {
    pub index: String,
    pub path: String,
    pub app_ids: Vec<String>,
}

/// Extracts all Steam library folders and their installed app IDs from `libraryfolders.vdf` content.
pub fn parse_steam_library_folders(vdf_content: &str) -> Result<Vec<SteamLibraryFolder>, VdfError> {
    let root = parse_vdf(vdf_content)?;
    let Some(folders_obj) = root.get_object_case_insensitive("libraryfolders") else {
        return Ok(Vec::new());
    };

    let mut result = Vec::new();
    for (index, val) in folders_obj.iter() {
        let VdfValue::Object(entry) = val else {
            continue;
        };
        let Some(lib_path) = entry.get_str_case_insensitive("path") else {
            continue;
        };
        let app_ids = entry
            .get_object_case_insensitive("apps")
            .map(|apps| apps.iter().map(|(k, _)| k.to_string()).collect())
            .unwrap_or_default();
        result.push(SteamLibraryFolder {
            index: index.to_string(),
            path: lib_path.to_string(),
            app_ids,
        });
    }
    Ok(result)
}
