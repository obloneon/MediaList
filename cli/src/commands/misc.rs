use crate::cli::{Cli, Shell};
use clap::CommandFactory;
use clap_complete::{Shell as ClapShell, generate};

/// Completions.
pub fn completions(shell: Shell) {
    let clap_shell = match shell {
        Shell::Bash => ClapShell::Bash,
        Shell::Zsh => ClapShell::Zsh,
        Shell::Fish => ClapShell::Fish,
        Shell::PowerShell => ClapShell::PowerShell,
    };
    generate(
        clap_shell,
        &mut Cli::command(),
        "medialist",
        &mut std::io::stdout(),
    );
}
