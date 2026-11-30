//! Regenerates `crates/fs-types/src/types_capnp.rs` from `crates/fs-types/schema/types.capnp` with our own pure-Rust
//! compiler (`capnp-compiler`, ADR 0040). No C++ toolchain needed. Run from the repository root.
//!
//! ```text
//! cargo run -p regenerate
//! ```
//!
//! Pattern: Command (one run, one output).

use capnp_compiler::CompileCommand;

fn main() {
    let mut cmd = CompileCommand::new();
    cmd.src_prefix("crates/fs-types/schema");
    cmd.file("crates/fs-types/schema/types.capnp");
    let request = cmd.run_bytes().expect("schema compilation failed");
    std::fs::create_dir_all("crates/fs-types/src").expect("create src");
    capnpc::codegen::CodeGenerationCommand::new()
        .output_directory("crates/fs-types/src")
        .run(&request[..])
        .expect("code generation failed");
    mark_non_exhaustive(
        "crates/fs-types/src/types_capnp.rs",
        &["BasicType", "CommandKind"],
    );
    println!("regenerated crates/fs-types/src/types_capnp.rs");
}

/// The generated enums grow (a new basic type, a new command kind): readers outside the crate must not match them
/// exhaustively (`coding.md`, public enums are `#[non_exhaustive]`; ADR 0093). capnpc has no switch for the
/// attribute, so it is put in front of the named enums after generation.
fn mark_non_exhaustive(path: &str, names: &[&str]) {
    let mut text = std::fs::read_to_string(path).expect("read generated file");
    for name in names {
        let head = format!("pub enum {name} {{");
        assert!(text.contains(&head), "enum {name} not found");
        text = text.replace(&head, &format!("#[non_exhaustive]\n{head}"));
    }
    std::fs::write(path, text).expect("write generated file");
}
