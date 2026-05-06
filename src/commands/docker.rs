use crate::cli::DockerAction;
use crate::utils::{find_project_root, ForgeError};
use std::error::Error;
use std::process::Command;

pub fn handle_docker(action: &DockerAction) -> Result<(), Box<dyn Error>> {
    let project_path = find_project_root()?;

    match action {
        DockerAction::Build => docker_build(&project_path),
        DockerAction::Up => docker_up(&project_path),
    }
}

fn docker_build(project_path: &std::path::Path) -> Result<(), Box<dyn Error>> {
    println!("Building Docker image...");

    let output = Command::new("docker")
        .args(["build", "-t", "app:latest", "."])
        .current_dir(project_path)
        .output()?;

    if output.status.success() {
        println!("Docker build successful!");
    } else {
        eprintln!("Docker build failed:");
        eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        return Err(Box::new(ForgeError::CopyError(
            "Docker build failed".to_string(),
        )));
    }

    Ok(())
}

fn docker_up(project_path: &std::path::Path) -> Result<(), Box<dyn Error>> {
    println!("Starting Docker Compose...");

    let output = Command::new("docker-compose")
        .args(["up", "-d"])
        .current_dir(project_path)
        .output()?;

    if output.status.success() {
        println!("Docker Compose started!");
        println!("Run 'docker-compose logs -f' to view logs");
    } else {
        eprintln!("Docker Compose failed:");
        eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        return Err(Box::new(ForgeError::CopyError(
            "Docker Compose failed".to_string(),
        )));
    }

    Ok(())
}
