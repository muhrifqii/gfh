use anyhow::Result;
use colored::*;
use gih::{
    Gih,
    config::RepoConfig,
    repo::{RepoStatus, Repository},
};
use std::path::{Path, PathBuf};

pub fn list(config_path: Option<&Path>, show_status: bool) -> Result<()> {
    let gih = Gih::from_config_file(config_path)?;
    let repos = gih.repos()?;

    if repos.is_empty() {
        println!("{}", "No repositories configured.".yellow());
        println!("Use {} to add repositories.", "gih scan".cyan());
        return Ok(());
    }

    println!(
        "{} repositories configured:\n",
        repos.len().to_string().green().bold()
    );

    for repo in repos {
        print!("{} ", repo.name.green().bold());
        println!("({})", repo.path.display().to_string().dimmed());

        if show_status {
            match repo.status() {
                Ok(status) => print_status(&status),
                Err(e) => println!("  {}: {}", "Error".red(), e),
            }
        }
        println!();
    }

    Ok(())
}

pub fn scan(config_path: Option<&Path>, paths: &[PathBuf], save: bool) -> Result<()> {
    let gih = Gih::from_config_file(config_path)?;

    let scan_paths = if paths.is_empty() {
        vec![std::env::current_dir()?]
    } else {
        paths.to_vec()
    };

    println!("{}", "Scanning for repositories...".cyan());
    let repos = gih.scan(&scan_paths)?;

    if repos.is_empty() {
        println!("{}", "No repositories found.".yellow());
        return Ok(());
    }

    println!(
        "\n{} repositories found:\n",
        repos.len().to_string().green().bold()
    );

    for repo in &repos {
        println!("  {} {}", "✓".green(), repo.path.display());
    }

    if save {
        let mut config = gih.config().clone();
        for repo in repos {
            // Check if already exists
            let exists = config.repos().iter().any(|r| r.path == repo.path);

            if !exists {
                config.add_repo(RepoConfig {
                    name: repo.name.clone(),
                    path: repo.path.clone(),
                    tags: Vec::new(),
                });
            }
        }
        config.save(config_path)?;
        println!("\n{}", "Repositories saved to config.".green());
    } else {
        println!(
            "\n{} Use {} to save these repositories.",
            "Tip:".cyan().bold(),
            "--save".yellow()
        );
    }

    Ok(())
}

pub fn status(config_path: Option<&Path>, only_dirty: bool) -> Result<()> {
    let gih = Gih::from_config_file(config_path)?;
    let repos = gih.repos()?;

    if repos.is_empty() {
        println!("{}", "No repositories configured.".yellow());
        return Ok(());
    }

    let mut found_any = false;

    for repo in repos {
        let status = match repo.status() {
            Ok(s) => s,
            Err(e) => {
                println!(
                    "\n{} {}",
                    repo.name.red().bold(),
                    format!("(error: {})", e).dimmed()
                );
                continue;
            }
        };

        if only_dirty && !status.is_dirty && status.ahead == 0 && status.behind == 0 {
            continue;
        }

        found_any = true;
        println!("\n{}", repo.name.green().bold());
        println!("  Path: {}", repo.path.display().to_string().dimmed());
        print_status(&status);
    }

    if !found_any && only_dirty {
        println!("{}", "All repositories are clean! 🎉".green().bold());
    }

    Ok(())
}

pub fn pull(config_path: Option<&Path>, filter: Option<&str>) -> Result<()> {
    let gih = Gih::from_config_file(config_path)?;
    let repos = gih.repos()?;

    if repos.is_empty() {
        println!("{}", "No repositories configured.".yellow());
        return Ok(());
    }

    for repo in repos {
        if let Some(f) = filter {
            if !repo.name.contains(f) {
                continue;
            }
        }

        println!("\n{} {}", "Pulling".cyan(), repo.name.bold());

        match repo.pull() {
            Ok(output) => {
                if output.success {
                    if !output.stdout.is_empty() {
                        println!("  {}", output.stdout.trim());
                    }
                    println!("  {} Successfully pulled", "✓".green());
                } else {
                    println!("  {} Pull failed:", "✗".red());
                    if !output.stderr.is_empty() {
                        for line in output.stderr.lines() {
                            println!("    {}", line.red());
                        }
                    }
                }
            }
            Err(e) => {
                println!("  {} Error: {}", "✗".red(), e);
            }
        }
    }

    Ok(())
}

pub fn push(config_path: Option<&Path>, filter: Option<&str>) -> Result<()> {
    let gih = Gih::from_config_file(config_path)?;
    let repos = gih.repos()?;

    if repos.is_empty() {
        println!("{}", "No repositories configured.".yellow());
        return Ok(());
    }

    for repo in repos {
        if let Some(f) = filter {
            if !repo.name.contains(f) {
                continue;
            }
        }

        println!("\n{} {}", "Pushing".cyan(), repo.name.bold());

        match repo.push() {
            Ok(output) => {
                if output.success {
                    if !output.stdout.is_empty() {
                        println!("  {}", output.stdout.trim());
                    }
                    println!("  {} Successfully pushed", "✓".green());
                } else {
                    println!("  {} Push failed:", "✗".red());
                    if !output.stderr.is_empty() {
                        for line in output.stderr.lines() {
                            println!("    {}", line.red());
                        }
                    }
                }
            }
            Err(e) => {
                println!("  {} Error: {}", "✗".red(), e);
            }
        }
    }

    Ok(())
}

pub fn execute(config_path: Option<&Path>, filter: Option<&str>, args: &[String]) -> Result<()> {
    let gih = Gih::from_config_file(config_path)?;
    let repos = gih.repos()?;

    if repos.is_empty() {
        println!("{}", "No repositories configured.".yellow());
        return Ok(());
    }

    if args.is_empty() {
        println!("{}", "No command specified.".yellow());
        return Ok(());
    }

    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();

    for repo in repos {
        if let Some(f) = filter {
            if !repo.name.contains(f) {
                continue;
            }
        }

        println!(
            "\n{} {} {}",
            "Executing in".cyan(),
            repo.name.bold(),
            format!("git {}", args.join(" ")).dimmed()
        );

        match repo.execute(&args_str) {
            Ok(output) => {
                if !output.stdout.is_empty() {
                    for line in output.stdout.lines() {
                        println!("  {}", line);
                    }
                }
                if !output.stderr.is_empty() {
                    for line in output.stderr.lines() {
                        println!("  {}", line.yellow());
                    }
                }
                if output.success {
                    println!("  {} Success", "✓".green());
                } else {
                    println!("  {} Failed", "✗".red());
                }
            }
            Err(e) => {
                println!("  {} Error: {}", "✗".red(), e);
            }
        }
    }

    Ok(())
}

pub fn add(
    config_path: Option<&Path>,
    path: PathBuf,
    name: Option<String>,
    tags: Vec<String>,
) -> Result<()> {
    let gih = Gih::from_config_file(config_path)?;
    let mut config = gih.config().clone();

    let repo = Repository::new(path.clone(), gih.backend().clone())?;
    let name = name.unwrap_or_else(|| repo.name.clone());

    config.add_repo(RepoConfig {
        name: name.clone(),
        path: path.clone(),
        tags,
    });

    config.save(config_path)?;

    println!("{} Added repository: {}", "✓".green(), name.bold());
    println!("  Path: {}", path.display());

    Ok(())
}

pub fn remove(config_path: Option<&Path>, repo_name: &str) -> Result<()> {
    let gih = Gih::from_config_file(config_path)?;
    let mut config = gih.config().clone();

    let initial_len = config.repos().len();
    config.remove_repo(repo_name);

    if config.repos().len() < initial_len {
        config.save(config_path)?;
        println!("{} Removed repository: {}", "✓".green(), repo_name.bold());
    } else {
        println!("{} Repository not found: {}", "✗".yellow(), repo_name);
    }

    Ok(())
}

fn print_status(status: &RepoStatus) {
    println!(
        "  Branch: {} ({})",
        status.branch.name.cyan(),
        status.branch.head_commit.dimmed()
    );

    if let Some(upstream) = &status.branch.upstream {
        println!("  Upstream: {}", upstream.dimmed());
    }

    if status.ahead > 0 {
        println!("  {} commits ahead", status.ahead.to_string().green());
    }
    if status.behind > 0 {
        println!("  {} commits behind", status.behind.to_string().red());
    }

    if status.is_dirty {
        if status.staged > 0 {
            println!("  {} staged changes", status.staged.to_string().green());
        }
        if status.modified > 0 {
            println!("  {} modified files", status.modified.to_string().yellow());
        }
        if status.untracked > 0 {
            println!("  {} untracked files", status.untracked.to_string().red());
        }
        if status.conflicted > 0 {
            println!(
                "  {} conflicted files",
                status.conflicted.to_string().red().bold()
            );
        }
    } else if status.ahead == 0 && status.behind == 0 {
        println!("  {}", "✓ Clean".green());
    }
}
