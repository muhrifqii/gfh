use anyhow::{Context, Result};
use gfh::configurer::entity::Config;
use rayon::prelude::*;
use std::process::Command;

pub fn execute_command(config: &Config, cmd_name: &str) -> Result<()> {
    let cmd = config
        .global_commands
        .get(cmd_name)
        .with_context(|| format!("Command '{}' not found in configuration", cmd_name))?;

    let results: Vec<Result<()>> = config
        .repositories
        .par_iter()
        .map(|repo| {
            println!("Executing '{}' in {}", cmd, repo.name);

            // Check if repository has a custom override for this command
            let cmd_to_execute = repo.commands.get(cmd_name).unwrap_or(cmd);

            let output = Command::new("sh")
                .arg("-c")
                .arg(cmd_to_execute)
                .current_dir(&repo.path)
                .output()
                .with_context(|| {
                    format!("Failed to execute command in repository {}", repo.name)
                })?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                anyhow::bail!(
                    "Command failed in repository {}: {}",
                    repo.name,
                    stderr.trim()
                );
            }

            // Print output only if there is any
            let stdout = String::from_utf8_lossy(&output.stdout);
            if !stdout.trim().is_empty() {
                println!("==> {} <==", repo.name);
                println!("{}", stdout.trim());
            }

            Ok(())
        })
        .collect();

    // Process all results
    results.into_iter().collect::<Result<Vec<()>>>()?;
    Ok(())
}
