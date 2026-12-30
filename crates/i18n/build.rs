use std::env;
use std::fs;
use std::path::Path;

use serde_json::{Map, Value};

const RUST_KEYWORDS: &[&str] = &[
    "type", "match", "ref", "in", "for", "loop", "move", "self", "super", "crate", "pub", "mod",
    "fn", "let", "mut", "const", "static", "struct", "enum", "impl", "trait", "where", "as", "use",
    "if", "else", "while", "return", "break", "continue", "true", "false", "async", "await", "dyn",
    "abstract", "become", "box", "do", "final", "macro", "override", "priv", "typeof", "unsized",
    "virtual", "yield", "try",
];

fn escape_ident(name: &str) -> String {
    if RUST_KEYWORDS.contains(&name) {
        format!("r#{name}")
    } else {
        name.to_string()
    }
}

fn emit_struct_and_const(
    struct_name: &str,
    map: &Map<String, Value>,
    dot_prefix: &str,
    structs_out: &mut String,
) -> String {
    let mut fields = String::new();
    let mut init_fields = String::new();

    for (key, val) in map {
        let ident = escape_ident(key);
        let full_path = if dot_prefix.is_empty() {
            key.clone()
        } else {
            format!("{dot_prefix}.{key}")
        };

        match val {
            Value::Object(child_map) => {
                let child_struct = format!("Msg_{}", full_path.replace('.', "_"));
                let child_init =
                    emit_struct_and_const(&child_struct, child_map, &full_path, structs_out);
                fields.push_str(&format!("    pub {ident}: {child_struct},\n"));
                init_fields.push_str(&format!("    {ident}: {child_init},\n"));
            }
            Value::String(_) => {
                fields.push_str(&format!("    pub {ident}: &'static str,\n"));
                init_fields.push_str(&format!("    {ident}: {full_path:?},\n"));
            }
            other => {
                panic!("Unsupported JSON value at '{full_path}': {other:?}");
            }
        }
    }

    structs_out.push_str(&format!(
        "#[allow(non_camel_case_types)]\n#[derive(Debug, Clone, Copy)]\npub struct {struct_name} {{\n{fields}}}\n\n"
    ));

    format!("{struct_name} {{\n{init_fields}}}")
}

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let en_path = Path::new(&manifest_dir).join("../../locales/en.json");
    println!("cargo:rerun-if-changed={}", en_path.display());

    let raw = fs::read_to_string(&en_path).expect("Failed to read locales/en.json");
    let root: Value = serde_json::from_str(&raw).expect("locales/en.json must be valid JSON");
    let root_map = root
        .as_object()
        .expect("locales/en.json root must be a JSON object");

    let mut structs_out = String::new();
    let root_init = emit_struct_and_const("Messages", root_map, "", &mut structs_out);
    let generated = format!("{structs_out}pub const MESSAGES: Messages = {root_init};\n");

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR");
    let out_path = Path::new(&out_dir).join("generated_keys.rs");
    fs::write(&out_path, generated).expect("Failed to write generated_keys.rs");
}
