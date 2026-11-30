use std::process::Command;

use anyhow::{Context, bail};

mod commit {
    include!(concat!(env!("OUT_DIR"), "/commit.rs"));
}

use commit::CommitOutcome;

fn main() -> anyhow::Result<()> {
    let output = Command::new("but")
        .args(["commit", "--json", "--message", "wip"])
        .output()
        .context("failed to run `but`, is it on PATH?")?;
    if !output.status.success() {
        bail!(
            "`but commit` failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let CommitOutcome {
        branch,
        change_id,
        commit_id,
    } = serde_json::from_slice(&output.stdout)?;

    let id = change_id.unwrap_or(commit_id);
    let branch = branch.map(|b| format!(" on {b}")).unwrap_or_default();
    println!("Everything committed in {id}{branch}");

    Ok(())
}
