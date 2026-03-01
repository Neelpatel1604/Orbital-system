use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=schemas/telemetry.fbs");

    // Attempt to regenerate the FlatBuffer bindings if flatc is available.
    // If flatc is not installed the committed src/telemetry_generated.rs is
    // used as-is -- the project builds without external tooling.
    let status = Command::new("flatc")
        .args(["--rust", "-o", "src/", "schemas/telemetry.fbs"])
        .status();

    match status {
        Ok(s) if s.success() => {
            println!("cargo:warning=flatc: regenerated src/telemetry_generated.rs from schema");
        }
        _ => {
            println!(
                "cargo:warning=flatc not found or failed; using committed telemetry_generated.rs"
            );
        }
    }
}
