//! A builder that mainly ensures that all required programs are present in the test environment

use std::{fs, process::Command};

const TARGET_DEPLOY_DIR: &str = "../../target/deploy";
const DEPS_DIR: &str = "../../deps";

// Prebuilt program binaries shipped in the repo for local testing.
const PREBUILT_PROGRAMS: &[&str] = &[
    "chainlink",
    "jupiter_v6",
    "lookup_table_registry",
    "pyth_receiver",
    "saber_stable_swap",
    "solayer",
    "spl_token_faucet",
    "squads",
    "stake_pool",
    "whirlpool",
];

// Glow workspace programs (must be built with anchor build; not in PREBUILT).
const GLOW_PROGRAMS: &[&str] = &[
    "glow_test_service",
    "glow_margin",
    "glow_margin_pool",
    "glow_metadata",
    "glow_airspace",
];

fn main() {
    fs::create_dir_all(TARGET_DEPLOY_DIR).unwrap();

    let needs_binaries = PREBUILT_PROGRAMS.iter().any(|program| {
        fs::metadata(format!("{TARGET_DEPLOY_DIR}/{program}.so")).is_err()
    });

    // Try to build from source if the toolchain is present, otherwise fall back to the
    // bundled binaries in deps/.
    if needs_binaries {
        let status = Command::new("anchor")
            .current_dir("..")
            .args(["build", "--", "--features", "testing"])
            .status();

        if let Err(err) = status.as_ref() {
            eprintln!(
                "anchor build not available ({err}); falling back to prebuilt program binaries"
            );
        } else if let Ok(status) = status {
            if !status.success() {
                eprintln!(
                    "anchor build failed (status: {status}); falling back to prebuilt program binaries"
                );
            }
        }
    }

    for program in PREBUILT_PROGRAMS.iter() {
        let program_path = format!("{TARGET_DEPLOY_DIR}/{program}.so");
        if fs::metadata(&program_path).is_ok() {
            continue;
        }

        let source_path = format!("{DEPS_DIR}/{program}.so");
        fs::copy(&source_path, &program_path).unwrap_or_else(|err| {
            panic!("missing prebuilt binary at {source_path}: {err}");
        });
    }

    // Ensure Glow workspace programs are built (needed for hosted tests including PoC).
    let needs_glow = GLOW_PROGRAMS.iter().any(|program| {
        fs::metadata(format!("{TARGET_DEPLOY_DIR}/{program}.so")).is_err()
    });
    if needs_glow {
        let status = Command::new("anchor")
            .current_dir("..")
            .args(["build", "--", "--features", "testing"])
            .status();
        if let Err(err) = status.as_ref() {
            eprintln!("anchor build not available ({err}); Glow program tests may fail.");
        } else if let Ok(s) = status {
            if !s.success() {
                eprintln!("anchor build failed; Glow program tests may fail.");
            }
        }
    }
}