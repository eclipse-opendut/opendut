use cicero::command_exit_ok::CommandExitOk;
use std::process::{Command, Stdio};

/// Start the application
#[derive(Clone, clap::Args)]
pub struct RunCli {
    /// Space or comma separated list of features to activate
    #[arg(long)]
    pub features: Vec<String>,

    /// Additional parameters to pass through to the started program
    #[arg(raw=true)]
    pub passthrough: Vec<String>,
}

impl RunCli {
    #[tracing::instrument(name="run", skip(self))]
    pub fn run(&self, package: &crate::Package) -> anyhow::Result<String> {
        let output = Command::new("cargo")
            .args(["run", "--package", package.name])
            .arg("--features").arg(self.features.join(","))
            .arg("--")
            .args(&self.passthrough)
            .stderr(Stdio::inherit())
            .output_exit_ok()?;

        let output = String::from_utf8(output.stdout)?;
        println!("{output}");

        Ok(output)
    }
}
