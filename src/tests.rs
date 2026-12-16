use crate::error::Error;
use crate::toml::{lookup, parse, split_path, Value};

const SAMPLE: &str = "\
# demo manifest
title = 'demo'
port = 8080
ratio = 0.75
debug = true
tags = ['cli', 'toml']
note = 'hash # stays'

[package]
name = 'tomread'
edition = 2021

[package.meta]
authors = ['ada', 'grace']
";

fn doc() -> Value {
    parse(SAMPLE).expect("sample parses")
}

#[test]
fn reads_root_scalars() {
    let doc = doc();
    let title = lookup(&doc, &split_path("title").unwrap()).unwrap();
    assert_eq!(title.render(), "demo");
    assert_eq!(title.type_name(), "string");
    let port = lookup(&doc, &split_path("port").unwrap()).unwrap();
    assert_eq!(port.type_name(), "integer");
    let ratio = lookup(&doc, &split_path("ratio").unwrap()).unwrap();
    assert_eq!(ratio.type_name(), "float");
    let debug = lookup(&doc, &split_path("debug").unwrap()).unwrap();
    assert_eq!(debug.render(), "true");
}

#[test]
fn reads_nested_keys() {
    let doc = doc();
    let name = lookup(&doc, &split_path("package.name").unwrap()).unwrap();
    assert_eq!(name.render(), "tomread");
    let authors = lookup(&doc, &split_path("package.meta.authors").unwrap()).unwrap();
    assert_eq!(authors.type_name(), "array");
    assert_eq!(authors.render(), "[ada, grace]");
}

#[test]
fn keeps_hash_inside_strings() {
    let doc = doc();
    let note = lookup(&doc, &split_path("note").unwrap()).unwrap();
    assert_eq!(note.render(), "hash # stays");
}

#[test]
fn missing_key_reports_path() {
    let doc = doc();
    let err = lookup(&doc, &split_path("package.license").unwrap()).unwrap_err();
    match err {
        Error::MissingKey(path) => assert_eq!(path, "package.license"),
        other => panic!("unexpected error {other}"),
    }
}

#[test]
fn scalar_is_not_a_table() {
    let doc = doc();
    let err = lookup(&doc, &split_path("title.inner").unwrap()).unwrap_err();
    match err {
        Error::NotATable(path) => assert_eq!(path, "title"),
        other => panic!("unexpected error {other}"),
    }
}

#[test]
fn duplicate_keys_fail() {
    let err = parse("a = 1\na = 2\n").unwrap_err();
    match err {
        Error::Parse { line, .. } => assert_eq!(line, 2),
        other => panic!("unexpected error {other}"),
    }
}

#[test]
fn empty_path_is_rejected() {
    assert!(split_path("package..name").is_err());
    assert!(split_path("").is_err());
}
