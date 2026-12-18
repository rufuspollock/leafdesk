//! Keeps the library's Git repository in step with its remote, so notes made on one device
//! reach the others without anyone running Git. One round: commit what Leafdesk keeps in the
//! library (records, collections, notes), fetch, merge, push. It never forces anything: when
//! something needs a person (a clash, a rewritten history, a merge left half done) it stops
//! and says so in plain words, and nothing written here is lost. Notes merge through the
//! union rule in `.gitattributes`, read with care by `notes.rs`.
//!
//! It runs the `git` program, so the remote's sign-in is whatever Git on this machine already
//! uses (the macOS keychain for GitHub over HTTPS, an SSH key). Git is never allowed to stop
//! and ask for a password.
use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[cfg(test)]
mod tests;

/// What one round did.
#[derive(Debug, Default)]
pub struct Report {
    /// Files a merge from the remote changed, as paths on this machine.
    pub changed: Vec<PathBuf>,
    pub committed: bool,
    pub pushed: bool,
    /// False when the repository has no remote to sync with; commits stay here.
    pub remote: bool,
}

/// Marker in the repository's `.git` folder: syncing is stopped until someone has looked.
const STOPPED: &str = "leafdesk-sync-stopped";
/// The remote commit the last round ended at, to notice history being rewritten.
const SYNCED: &str = "leafdesk-synced";
/// Longest any one Git command may run.
const PATIENCE: Duration = Duration::from_secs(90);

/// The file that switches syncing off for this machine.
fn off_marker() -> PathBuf {
    crate::data_dir().join("sync-off")
}

pub fn enabled() -> bool {
    !off_marker().exists()
}

pub fn set_enabled(on: bool) -> Result<()> {
    let marker = off_marker();
    if on {
        match std::fs::remove_file(&marker) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    } else {
        std::fs::create_dir_all(marker.parent().context("No data folder")?)?;
        std::fs::write(
            &marker,
            "Leafdesk does not sync the library on this machine.\n",
        )?;
        Ok(())
    }
}

/// Lets syncing start again after it stopped on a rewritten history.
pub fn resume(root: &Path) -> Result<()> {
    let git_dir = root.join(".git");
    for name in [STOPPED, SYNCED] {
        match std::fs::remove_file(git_dir.join(name)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
    }
    Ok(())
}

struct Output {
    ok: bool,
    stdout: String,
    stderr: String,
}

fn git(root: &Path, args: &[&str]) -> Result<Output> {
    let mut command = Command::new("git");
    command
        .args(["-c", "core.quotepath=off"])
        .args(args)
        .current_dir(root)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ASKPASS", "true")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if std::env::var_os("GIT_SSH_COMMAND").is_none() {
        command.env(
            "GIT_SSH_COMMAND",
            "ssh -o BatchMode=yes -o ConnectTimeout=20",
        );
    }
    let mut child = command
        .spawn()
        .context("Couldn’t run git. Is Git installed on this Mac?")?;
    // Read both pipes while waiting, so a chatty command cannot block on a full pipe.
    let read = |pipe: Option<Box<dyn std::io::Read + Send>>| {
        std::thread::spawn(move || {
            let mut text = String::new();
            if let Some(mut pipe) = pipe {
                let _ = pipe.read_to_string(&mut text);
            }
            text
        })
    };
    let stdout = read(child.stdout.take().map(|p| Box::new(p) as _));
    let stderr = read(child.stderr.take().map(|p| Box::new(p) as _));
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if started.elapsed() > PATIENCE {
            let _ = child.kill();
            let _ = child.wait();
            bail!("git {} took too long and was stopped", args.join(" "));
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    Ok(Output {
        ok: status.success(),
        stdout: stdout.join().unwrap_or_default(),
        stderr: stderr.join().unwrap_or_default(),
    })
}

/// Runs git and returns its output, or fails with git's own first line of complaint.
fn must(root: &Path, args: &[&str]) -> Result<String> {
    let out = git(root, args)?;
    if !out.ok {
        bail!("git {} failed: {}", args.join(" "), first_line(&out.stderr));
    }
    Ok(out.stdout.trim().to_owned())
}

fn first_line(text: &str) -> &str {
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("no message")
}

fn is_ancestor(root: &Path, older: &str, newer: &str) -> Result<bool> {
    Ok(git(root, &["merge-base", "--is-ancestor", older, newer])?.ok)
}

/// What Leafdesk keeps in a library and commits on its own. Anything else in the repository
/// (a README, scripts, hand-made files) is left for its owner to commit.
fn kept(root: &Path) -> Vec<String> {
    use crate::library::capture::{COLLECTIONS, SOURCES, folder};
    let mut specs = Vec::new();
    for name in [SOURCES, COLLECTIONS] {
        let dir = folder(root, name);
        if dir.is_dir()
            && let Some(name) = dir.file_name()
        {
            specs.push(name.to_string_lossy().into_owned());
        }
    }
    for name in [".gitattributes", "storage.json"] {
        if root.join(name).exists() {
            specs.push(name.to_owned());
        }
    }
    specs
}

/// A path as it is said to a person, with the home folder as `~`.
fn tilde(path: &Path) -> String {
    match dirs::home_dir().and_then(|home| path.strip_prefix(home).ok().map(Path::to_owned)) {
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

fn machine_name() -> String {
    let mut buf = [0u8; 256];
    // SAFETY: the buffer outlives the call and its length is passed with it.
    let ok = unsafe { libc::gethostname(buf.as_mut_ptr().cast(), buf.len()) } == 0;
    let name = if ok {
        let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
        String::from_utf8_lossy(&buf[..end]).into_owned()
    } else {
        String::new()
    };
    let name = name.trim_end_matches(".local").trim();
    if name.is_empty() {
        "this Mac".into()
    } else {
        name.into()
    }
}

/// Commits records, collections and notes that changed, and nothing else.
fn commit(root: &Path) -> Result<bool> {
    let specs = kept(root);
    if specs.is_empty() {
        return Ok(false);
    }
    let with = |head: &[&str]| -> Vec<String> {
        head.iter()
            .map(|s| (*s).to_owned())
            .chain(std::iter::once("--".to_owned()))
            .chain(specs.iter().cloned())
            .collect()
    };
    let run = |args: Vec<String>| git(root, &args.iter().map(String::as_str).collect::<Vec<_>>());
    let added = run(with(&["add", "-A"]))?;
    if !added.ok {
        bail!("Couldn’t record changes: {}", first_line(&added.stderr));
    }
    if run(with(&["diff", "--cached", "--quiet"]))?.ok {
        return Ok(false);
    }
    let mut args: Vec<String> = Vec::new();
    // A machine where Git was never told who is committing still gets a commit.
    if must(root, &["config", "user.name"]).is_err() {
        args.extend(["-c", "user.name=Leafdesk"].map(String::from));
    }
    if must(root, &["config", "user.email"]).is_err() {
        args.extend(["-c", "user.email=leafdesk@localhost"].map(String::from));
    }
    let message = format!("Notes and records from {}", machine_name());
    // `--only` with paths commits just those, whatever else someone has staged by hand.
    args.extend(with(&["commit", "-q", "-m", &message]));
    let done = run(args)?;
    if !done.ok {
        bail!("Couldn’t commit: {}", first_line(&done.stderr));
    }
    Ok(true)
}

/// Clears what a Git command killed halfway leaves behind, or says what needs a person.
fn check_state(root: &Path) -> Result<()> {
    let git_dir = root.join(".git");
    if git_dir.join(STOPPED).exists() {
        let note = std::fs::read_to_string(git_dir.join(STOPPED)).unwrap_or_default();
        bail!("{}", note.trim());
    }
    for (name, what) in [
        ("MERGE_HEAD", "a merge"),
        ("rebase-merge", "a rebase"),
        ("rebase-apply", "a rebase"),
        ("CHERRY_PICK_HEAD", "a cherry-pick"),
    ] {
        if git_dir.join(name).exists() {
            bail!(
                "The library’s Git repository is in the middle of {what}. Finish or abort it in \
                 Terminal (in {}), and Leafdesk will sync again.",
                tilde(root)
            );
        }
    }
    let lock = git_dir.join("index.lock");
    if let Ok(meta) = std::fs::metadata(&lock) {
        let age = meta.modified().ok().and_then(|t| t.elapsed().ok());
        // A lock this old belongs to a Git that was killed; a fresh one to a Git at work.
        if age.is_some_and(|a| a > Duration::from_secs(600)) {
            std::fs::remove_file(&lock)?;
        } else {
            bail!("Git is busy in the library. Leafdesk will try again shortly.");
        }
    }
    Ok(())
}

/// One round of syncing the repository at `root`. A folder that is not a Git repository is
/// left alone.
pub fn sync(root: &Path) -> Result<Report> {
    let mut report = Report::default();
    if !root.join(".git").exists() {
        return Ok(report);
    }
    check_state(root)?;
    report.committed = commit(root)?;

    let branch = must(root, &["symbolic-ref", "--short", "-q", "HEAD"])
        .context("The library’s repository is not on a branch")?;
    let remote = git(root, &["config", &format!("branch.{branch}.remote")])?;
    let merge = git(root, &["config", &format!("branch.{branch}.merge")])?;
    if !remote.ok || !merge.ok {
        // No remote to sync with: the commit stays on this machine.
        return Ok(report);
    }
    report.remote = true;
    let remote = remote.stdout.trim().to_owned();
    let remote_branch = merge
        .stdout
        .trim()
        .trim_start_matches("refs/heads/")
        .to_owned();

    let fetched = git(root, &["fetch", "-q", &remote])?;
    if !fetched.ok {
        bail!(
            "Couldn’t reach {remote}: {}. Your notes are saved here and will go up next time.",
            first_line(&fetched.stderr)
        );
    }
    let upstream = format!("refs/remotes/{remote}/{remote_branch}");
    // None when the remote has no such branch yet: the first push makes it.
    let theirs = must(root, &["rev-parse", "-q", "--verify", &upstream]).ok();

    // History on the remote that no longer contains what this machine last synced with was
    // rewritten. Merging would bring back what was removed, so stop and keep local work safe.
    let synced_file = root.join(".git").join(SYNCED);
    if let (Some(theirs), Ok(last)) = (&theirs, std::fs::read_to_string(&synced_file)) {
        let last = last.trim();
        if !last.is_empty() && !is_ancestor(root, last, theirs)? {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let rescue = format!("leafdesk-rescue-{stamp}");
            must(root, &["branch", &rescue, "HEAD"])?;
            let note = format!(
                "The library’s history on {remote} was rewritten, so Leafdesk stopped syncing \
                 to avoid bringing back what was removed. Everything from this Mac is safe on \
                 the branch {rescue}. Once the repository is how you want it, run `leafdesk \
                 sync resume`."
            );
            std::fs::write(root.join(".git").join(STOPPED), &note)?;
            bail!("{note}");
        }
    }

    if let Some(theirs) = &theirs {
        let before = must(root, &["rev-parse", "HEAD"])?;
        if !is_ancestor(root, theirs, "HEAD")? {
            let merged = git(root, &["merge", "-q", "--no-edit", theirs])?;
            if !merged.ok {
                let clashing = git(root, &["diff", "--name-only", "--diff-filter=U"])?.stdout;
                let _ = git(root, &["merge", "--abort"]);
                let files: Vec<&str> = clashing.lines().take(3).collect();
                bail!(
                    "Changes from {remote} clash with changes on this Mac{}. Nothing was lost. \
                     Merge them in Terminal (in {}), and Leafdesk will sync again.",
                    if files.is_empty() {
                        String::new()
                    } else {
                        format!(" in {}", files.join(", "))
                    },
                    tilde(root)
                );
            }
            let changed = must(root, &["diff", "--name-only", &before, "HEAD"])?;
            report.changed = changed.lines().map(|l| root.join(l)).collect();
        }
    }

    let ahead = match &theirs {
        Some(theirs) => !is_ancestor(root, "HEAD", theirs)?,
        None => true,
    };
    if ahead {
        let pushed = git(
            root,
            &[
                "push",
                "-q",
                &remote,
                &format!("HEAD:refs/heads/{remote_branch}"),
            ],
        )?;
        if !pushed.ok {
            bail!(
                "Couldn’t send notes to {remote}: {}. They are saved here and will go up next time.",
                first_line(&pushed.stderr)
            );
        }
        report.pushed = true;
    }
    if let Ok(now) = must(root, &["rev-parse", "-q", "--verify", &upstream]) {
        std::fs::write(&synced_file, now + "\n")?;
    }
    Ok(report)
}
