use std::env;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=build.rs");

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?);
    let patch = env::var("CARGO_PKG_VERSION_PATCH")?;

    let module = format!(
        "#[doc(hidden)]
pub mod __private{patch} {{
    pub use crate::private::*;
}}
"
    );

    fs::write(out_dir.join("private.rs"), module)?;
    Ok(())
}
