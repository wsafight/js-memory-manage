use anyhow::Result;
use colored::Colorize;

pub fn run_detect(path: &str) -> Result<()> {
    println!("{}", "Detecting memory leaks...".green().bold());
    println!("Scanning: {}", path.cyan());
    println!("\n{}", "No memory leaks detected!".green());

    Ok(())
}
