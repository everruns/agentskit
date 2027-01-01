//! Standalone hosts supply their own documentation and skills. Never discover
//! or embed files from the embedding application's parent directories.
use std::{env, fs, io, path::PathBuf};

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-check-cfg=cfg(everruns_has_workspace_docs)");
    println!("cargo:rustc-check-cfg=cfg(everruns_has_workspace_skills)");
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("no OUT_DIR"))?);
    for file in [
        "knowledge_docs.rs",
        "platform_docs_mdx.rs",
        "platform_skills.rs",
    ] {
        fs::write(out.join(file), "&[]")?;
    }
    Ok(())
}
