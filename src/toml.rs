use std::collections::BTreeMap;

use crate::error::{Error, Result};

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Array(Vec<Value>),
    Table(BTreeMap<String, Value>),
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Str(_) => "string",
            Value::Int(_) => "integer",
            Value::Float(_) => "float",
            Value::Bool(_) => "boolean",
            Value::Array(_) => "array",
            Value::Table(_) => "table",
        }
    }

    pub fn render(&self) -> String {
        match self {
            Value::Str(text) => text.clone(),
            Value::Int(number) => number.to_string(),
            Value::Float(number) => format!("{number}"),
            Value::Bool(flag) => flag.to_string(),
            Value::Array(items) => {
                let parts: Vec<String> = items.iter().map(Value::render).collect();
                format!("[{}]", parts.join(", "))
            }
            Value::Table(map) => format!("<table:{}>", map.len()),
        }
    }
}

pub fn split_path(raw: &str) -> Result<Vec<String>> {
    let mut parts = Vec::new();
    let mut buf = String::new();
    let mut quote: Option<char> = None;
    for ch in raw.chars() {
        if let Some(mark) = quote {
            if ch == mark {
                quote = None;
            } else {
                buf.push(ch);
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '.' => {
                let segment = buf.trim().to_string();
                if segment.is_empty() {
                    return Err(Error::BadPath(raw.to_string()));
                }
                parts.push(segment);
                buf.clear();
            }
            _ => buf.push(ch),
        }
    }
    let segment = buf.trim().to_string();
    if segment.is_empty() {
        return Err(Error::BadPath(raw.to_string()));
    }
    parts.push(segment);
    Ok(parts)
}

pub fn lookup<'a>(root: &'a Value, path: &[String]) -> Result<&'a Value> {
    let mut cursor = root;
    for (index, segment) in path.iter().enumerate() {
        match cursor {
            Value::Table(map) => {
                cursor = map
                    .get(segment)
                    .ok_or_else(|| Error::MissingKey(path[..=index].join(".")))?;
            }
            _ => return Err(Error::NotATable(path[..index].join("."))),
        }
    }
    Ok(cursor)
}

pub fn parse(input: &str) -> Result<Value> {
    let mut root: BTreeMap<String, Value> = BTreeMap::new();
    let mut current: Vec<String> = Vec::new();
    for (index, raw) in input.lines().enumerate() {
        let line_no = index + 1;
        let cleaned = strip_comment(raw);
        let line = cleaned.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let inner = line[1..line.len() - 1].trim();
            if inner.is_empty() {
                return Err(Error::Parse { line: line_no, detail: "empty table header".to_string() });
            }
            current = split_path(inner)?;
            let _ = ensure_table(&mut root, &current, line_no)?;
            continue;
        }
        let (key_part, value_part) = split_assignment(line).ok_or_else(|| Error::Parse {
            line: line_no,
            detail: "expected key = value".to_string(),
        })?;
        let mut path = current.clone();
        path.extend(split_path(key_part)?);
        let value = parse_value(value_part, line_no)?;
        insert(&mut root, &path, value, line_no)?;
    }
    Ok(Value::Table(root))
}

fn ensure_table<'a>(
    mut cursor: &'a mut BTreeMap<String, Value>,
    path: &[String],
    line_no: usize,
) -> Result<&'a mut BTreeMap<String, Value>> {
    for segment in path {
        if !cursor.contains_key(segment) {
            cursor.insert(segment.clone(), Value::Table(BTreeMap::new()));
        }
        match cursor.get_mut(segment) {
            Some(Value::Table(next)) => cursor = next,
            _ => {
                return Err(Error::Parse { line: line_no, detail: format!("{segment} is not a table") });
            }
        }
    }
    Ok(cursor)
}

fn insert(root: &mut BTreeMap<String, Value>, path: &[String], value: Value, line_no: usize) -> Result<()> {
    let (last, prefix) = match path.split_last() {
        Some(parts) => parts,
        None => return Err(Error::BadPath(String::new())),
    };
    let table = ensure_table(root, prefix, line_no)?;
    if table.contains_key(last) {
        return Err(Error::Parse { line: line_no, detail: format!("duplicate key {last}") });
    }
    table.insert(last.clone(), value);
    Ok(())
}

fn split_assignment(line: &str) -> Option<(&str, &str)> {
    let mut quote: Option<char> = None;
    for (index, ch) in line.char_indices() {
        if let Some(mark) = quote {
            if ch == mark {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '=' => return Some((&line[..index], &line[index + 1..])),
            _ => {}
        }
    }
    None
}

fn strip_comment(line: &str) -> String {
    let mut out = String::new();
    let mut quote: Option<char> = None;
    for ch in line.chars() {
        if let Some(mark) = quote {
            out.push(ch);
            if ch == mark {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => {
                quote = Some(ch);
                out.push(ch);
            }
            '#' => break,
            _ => out.push(ch),
        }
    }
    out
}

fn split_top_level(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut buf = String::new();
    let mut quote: Option<char> = None;
    for ch in text.chars() {
        if let Some(mark) = quote {
            buf.push(ch);
            if ch == mark {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => {
                quote = Some(ch);
                buf.push(ch);
            }
            ',' => {
                out.push(buf.clone());
                buf.clear();
            }
            _ => buf.push(ch),
        }
    }
    out.push(buf);
    out
}

fn parse_value(raw: &str, line_no: usize) -> Result<Value> {
    let text = raw.trim();
    if text.is_empty() {
        return Err(Error::Parse { line: line_no, detail: "missing value".to_string() });
    }
    if text.len() >= 2 && text.starts_with('"') && text.ends_with('"') {
        return Ok(Value::Str(text[1..text.len() - 1].to_string()));
    }
    if text.len() >= 2 && text.starts_with('\'') && text.ends_with('\'') {
        return Ok(Value::Str(text[1..text.len() - 1].to_string()));
    }
    if text.starts_with('[') {
        if !text.ends_with(']') {
            return Err(Error::Parse { line: line_no, detail: "unterminated array".to_string() });
        }
        let mut items = Vec::new();
        for piece in split_top_level(&text[1..text.len() - 1]) {
            let piece = piece.trim();
            if !piece.is_empty() {
                items.push(parse_value(piece, line_no)?);
            }
        }
        return Ok(Value::Array(items));
    }
    match text {
        "true" => return Ok(Value::Bool(true)),
        "false" => return Ok(Value::Bool(false)),
        _ => {}
    }
    let plain = text.replace('_', "");
    if let Ok(number) = plain.parse::<i64>() {
        return Ok(Value::Int(number));
    }
    if let Ok(number) = plain.parse::<f64>() {
        return Ok(Value::Float(number));
    }
    Err(Error::Parse { line: line_no, detail: format!("cannot read value {text}") })
}
