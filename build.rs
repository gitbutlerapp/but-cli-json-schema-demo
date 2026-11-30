//! Generates Rust types from the JSON schema that `but commit --json-schema` prints.

use std::{env, path::PathBuf, process::Command};

use anyhow::{Context, bail};

fn main() -> anyhow::Result<()> {
    rerun_when_but_changes();

    let output = Command::new("but")
        .args(["commit", "--json-schema"])
        .output()
        .context("failed to run `but`, is it on PATH?")?;
    if !output.status.success() {
        bail!(
            "`but commit --json-schema` failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let schema: schemars::schema::RootSchema = serde_json::from_slice(&output.stdout)?;

    let mut type_space = typify::TypeSpace::new(&typify::TypeSpaceSettings::default());
    type_space.add_root_schema(schema)?;

    let out = PathBuf::from(env::var("OUT_DIR")?).join("commit.rs");
    std::fs::write(&out, type_space.to_stream()?.to_string())?;
    Ok(())
}

fn rerun_when_but_changes() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-env-changed=PATH");
    let Some(path) = env::var_os("PATH") else {
        return;
    };
    if let Some(but) = env::split_paths(&path)
        .map(|dir| dir.join("but"))
        .find(|candidate| candidate.is_file())
    {
        println!("cargo::rerun-if-changed={}", but.display());
    }
}
