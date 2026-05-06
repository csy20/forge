use crate::utils::{find_project_root, read_forge_config, ForgeError};
use std::error::Error;
use std::process::Command;

pub fn handle_test() -> Result<(), Box<dyn Error>> {
    let project_path = find_project_root()?;
    let config = read_forge_config(&project_path)?;

    let template = config
        .get("template")
        .ok_or_else(|| Box::new(ForgeError::NoTemplateConfigured))?;

    match template.as_str() {
        "node-express" | "react-vite" | "fullstack" => run_npm_test(&project_path),
        "rust-lib" => run_rust_test(&project_path),
        _ => Err(Box::new(ForgeError::TemplateNotFound(template.clone()))),
    }
}

fn run_npm_test(project_path: &std::path::Path) -> Result<(), Box<dyn Error>> {
    let output = Command::new("npm")
        .args(["test", "--", "--passWithNoTests"])
        .current_dir(project_path)
        .output()?;

    if output.status.success() {
        println!("Tests passed!");
        if !output.stdout.is_empty() {
            println!("{}", String::from_utf8_lossy(&output.stdout));
        }
    } else {
        eprintln!("Tests failed:");
        eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        std::process::exit(1);
    }

    Ok(())
}

fn run_rust_test(project_path: &std::path::Path) -> Result<(), Box<dyn Error>> {
    let output = Command::new("cargo")
        .args(["test", "--", "--nocapture"])
        .current_dir(project_path)
        .output()?;

    if output.status.success() {
        println!("Tests passed!");
        if !output.stdout.is_empty() {
            println!("{}", String::from_utf8_lossy(&output.stdout));
        }
    } else {
        eprintln!("Tests failed:");
        eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        std::process::exit(1);
    }

    Ok(())
}
