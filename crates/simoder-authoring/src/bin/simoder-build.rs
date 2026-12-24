#![forbid(unsafe_code)]

//! `simoder-build` CLI binary for compiling immutable mod generations and running `--check`.

use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use simoder_authoring::{
    build_mod_generation, check_mod_project, inspect_source_project, stage_authoring_distribution,
};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    if args.len() == 3 && args[1] == "--check" {
        let mod_dir = PathBuf::from(&args[2]);
        let project = match inspect_source_project(&mod_dir) {
            Ok(p) => p,
            Err(err) => {
                eprintln!("{err}");
                return ExitCode::FAILURE;
            }
        };
        match check_mod_project(&mod_dir) {
            Ok(logs) => {
                for msg in logs {
                    println!("[{}] {msg}", project.manifest.metadata.id);
                }
                println!("Script lifecycle check passed outside the game.");
                return ExitCode::SUCCESS;
            }
            Err(err) => {
                eprintln!("{err}");
                return ExitCode::FAILURE;
            }
        }
    }

    if args.len() == 3 && args[1] == "--stage" {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .unwrap_or_else(|| Path::new("."));
        let prefix = PathBuf::from(&args[2]);
        match stage_authoring_distribution(repo_root, &prefix) {
            Ok(staged) => {
                println!(
                    "Staged {} authoring files to {}",
                    staged.len(),
                    prefix.display()
                );
                return ExitCode::SUCCESS;
            }
            Err(err) => {
                eprintln!("{err}");
                return ExitCode::FAILURE;
            }
        }
    }

    if args.len() == 3 {
        let mod_dir = PathBuf::from(&args[1]);
        let cache_dir = PathBuf::from(&args[2]);
        match build_mod_generation(&mod_dir, &cache_dir) {
            Ok(generation_path) => {
                println!("{}", generation_path.display());
                return ExitCode::SUCCESS;
            }
            Err(err) => {
                eprintln!("{err}");
                return ExitCode::FAILURE;
            }
        }
    }

    eprintln!(
        "Usage:\n  simoder-build.exe <source-mod-directory> <mods/cache-directory>\n  simoder-build.exe --check <source-mod-directory>\n  simoder-build.exe --stage <install-prefix>"
    );
    ExitCode::FAILURE
}
