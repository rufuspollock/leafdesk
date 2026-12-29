use super::*;
use std::fs;

/// A bare remote and two clones of it, as two devices would have.
struct World {
    _dir: tempfile::TempDir,
    remote: PathBuf,
    desk: PathBuf,
    phone: PathBuf,
}

fn run(dir: &Path, args: &[&str]) -> bool {
    std::process::Command::new("git")
        .args(["-c", "init.defaultBranch=main"])
        .args(args)
        .current_dir(dir)
        .output()
        .is_ok_and(|o| o.status.success())
}

fn world() -> Option<World> {
    let dir = tempfile::tempdir().unwrap();
    let remote = dir.path().join("remote.git");
    fs::create_dir(&remote).unwrap();
    if !run(&remote, &["init", "-q", "--bare"]) {
        eprintln!("git is not available; sync check skipped");
        return None;
    }
    let seed = dir.path().join("seed");
    fs::create_dir_all(seed.join("sources")).unwrap();
    fs::write(
        seed.join(".gitattributes"),
        "*.notes.md merge=union\n*.notes.jsonl merge=union\n",
    )
    .unwrap();
    fs::write(seed.join(".gitignore"), "/files/\n").unwrap();
    fs::write(
        seed.join("sources/garden.md"),
        "---\ntitle: The Garden\n---\n",
    )
    .unwrap();
    assert!(run(&seed, &["init", "-q"]));
    identity(&seed);
    assert!(run(&seed, &["add", "-A"]) && run(&seed, &["commit", "-qm", "seed"]));
    assert!(run(
        &seed,
        &[
            "push",
            "-q",
            remote.to_str().unwrap(),
            "HEAD:refs/heads/main"
        ]
    ));
    let clone = |name: &str| {
        let path = dir.path().join(name);
        assert!(run(
            dir.path(),
            &["clone", "-q", remote.to_str().unwrap(), name]
        ));
        identity(&path);
        path
    };
    let (desk, phone) = (clone("desk"), clone("phone"));
    Some(World {
        _dir: dir,
        remote,
        desk,
        phone,
    })
}

fn identity(repo: &Path) {
    assert!(run(repo, &["config", "user.name", "Test"]));
    assert!(run(repo, &["config", "user.email", "test@example.org"]));
    assert!(run(repo, &["config", "commit.gpgsign", "false"]));
}

fn append(path: &Path, line: &str) {
    let mut text = fs::read_to_string(path).unwrap_or_default();
    text.push_str(line);
    text.push('\n');
    fs::write(path, text).unwrap();
}

#[test]
fn a_note_written_on_one_device_reaches_the_other() {
    let Some(w) = world() else { return };
    append(
        &w.desk.join("sources/garden.notes.md"),
        "> a slow argument ^aaaa1111",
    );
    let sent = sync(&w.desk).unwrap();
    assert!(sent.committed && sent.pushed && sent.remote);
    let got = sync(&w.phone).unwrap();
    assert_eq!(got.changed, vec![w.phone.join("sources/garden.notes.md")]);
    assert!(
        fs::read_to_string(w.phone.join("sources/garden.notes.md"))
            .unwrap()
            .contains("slow argument")
    );
    // Nothing left to do on either side.
    let again = sync(&w.desk).unwrap();
    assert!(!again.committed && !again.pushed && again.changed.is_empty());
}

#[test]
fn notes_added_on_both_devices_both_survive() {
    let Some(w) = world() else { return };
    let notes = "sources/garden.notes.md";
    append(&w.desk.join(notes), "# Notes on The Garden\n");
    sync(&w.desk).unwrap();
    sync(&w.phone).unwrap();
    append(&w.desk.join(notes), "> from the desk ^dddd0000");
    append(&w.phone.join(notes), "> from the phone ^pppp0000");
    sync(&w.desk).unwrap();
    let phone = sync(&w.phone).unwrap();
    assert!(phone.pushed && phone.changed.contains(&w.phone.join(notes)));
    sync(&w.desk).unwrap();
    for repo in [&w.desk, &w.phone] {
        let text = fs::read_to_string(repo.join(notes)).unwrap();
        assert!(
            text.contains("from the desk") && text.contains("from the phone"),
            "{text}"
        );
    }
}

#[test]
fn only_what_leafdesk_keeps_is_committed() {
    let Some(w) = world() else { return };
    fs::write(w.desk.join("README.md"), "half written\n").unwrap();
    fs::write(w.desk.join("sources/new.md"), "---\ntitle: New\n---\n").unwrap();
    // Something staged by hand stays staged and uncommitted.
    fs::write(w.desk.join("script.sh"), "echo hi\n").unwrap();
    assert!(run(&w.desk, &["add", "script.sh"]));
    assert!(sync(&w.desk).unwrap().committed);
    let shown = must(&w.desk, &["show", "--name-only", "--format=", "HEAD"]).unwrap();
    assert_eq!(shown, "sources/new.md");
    let status = must(&w.desk, &["status", "--porcelain"]).unwrap();
    assert!(
        status.contains("A  script.sh") && status.contains("?? README.md"),
        "{status}"
    );
}

#[test]
fn a_repository_without_a_remote_still_gets_its_commits() {
    let Some(w) = world() else { return };
    assert!(run(&w.desk, &["remote", "remove", "origin"]));
    append(
        &w.desk.join("sources/garden.notes.md"),
        "> kept here ^kkkk0000",
    );
    let report = sync(&w.desk).unwrap();
    assert!(report.committed && !report.remote && !report.pushed);
}

#[test]
fn a_clash_stops_with_nothing_lost_and_no_merge_left_open() {
    let Some(w) = world() else { return };
    let record = "sources/garden.md";
    fs::write(w.desk.join(record), "---\ntitle: The Garden, desk\n---\n").unwrap();
    fs::write(w.phone.join(record), "---\ntitle: The Garden, phone\n---\n").unwrap();
    sync(&w.desk).unwrap();
    let error = sync(&w.phone).unwrap_err().to_string();
    assert!(error.contains("clash") && error.contains(record), "{error}");
    assert!(!w.phone.join(".git/MERGE_HEAD").exists());
    let text = fs::read_to_string(w.phone.join(record)).unwrap();
    assert!(text.contains("phone"));
    assert!(
        must(&w.phone, &["log", "-1", "--format=%s"])
            .unwrap()
            .starts_with("Notes and records")
    );
}

#[test]
fn a_rewritten_history_stops_syncing_and_keeps_local_work_on_a_branch() {
    let Some(w) = world() else { return };
    append(&w.desk.join("sources/garden.notes.md"), "> first ^ffff0000");
    sync(&w.desk).unwrap();
    sync(&w.phone).unwrap();
    // Someone rewrites the remote: back to the seed, with a different commit on top.
    assert!(run(&w.phone, &["reset", "-q", "--hard", "HEAD~1"]));
    fs::write(w.phone.join("sources/other.md"), "---\ntitle: Other\n---\n").unwrap();
    assert!(run(&w.phone, &["add", "-A"]) && run(&w.phone, &["commit", "-qm", "rewrite"]));
    assert!(run(
        &w.phone,
        &["push", "-q", "--force", "origin", "HEAD:main"]
    ));
    append(
        &w.desk.join("sources/garden.notes.md"),
        "> second ^ssss0000",
    );
    let error = sync(&w.desk).unwrap_err().to_string();
    assert!(
        error.contains("rewritten") && error.contains("leafdesk-rescue-"),
        "{error}"
    );
    let branches = must(&w.desk, &["branch", "--list", "leafdesk-rescue-*"]).unwrap();
    assert!(!branches.is_empty());
    // Nothing went to the remote, and syncing stays stopped until resumed.
    let remote_head = must(&w.remote, &["rev-parse", "refs/heads/main"]).unwrap();
    assert_eq!(remote_head, must(&w.phone, &["rev-parse", "HEAD"]).unwrap());
    assert!(sync(&w.desk).unwrap_err().to_string().contains("rewritten"));
    resume(&w.desk).unwrap();
    assert!(!w.desk.join(".git").join(STOPPED).exists());
}

#[test]
fn a_merge_left_open_by_hand_is_left_for_its_owner() {
    let Some(w) = world() else { return };
    fs::write(w.desk.join(".git/MERGE_HEAD"), "0000\n").unwrap();
    let error = sync(&w.desk).unwrap_err().to_string();
    assert!(error.contains("middle of a merge"), "{error}");
}

#[test]
fn a_stale_lock_from_a_killed_git_is_cleared() {
    let Some(w) = world() else { return };
    let lock = w.desk.join(".git/index.lock");
    fs::write(&lock, "").unwrap();
    // A fresh lock is a Git at work.
    assert!(sync(&w.desk).unwrap_err().to_string().contains("busy"));
    let old = std::time::SystemTime::now() - Duration::from_secs(3600);
    fs::File::options()
        .write(true)
        .open(&lock)
        .unwrap()
        .set_modified(old)
        .unwrap();
    append(
        &w.desk.join("sources/garden.notes.md"),
        "> after the lock ^llll0000",
    );
    assert!(sync(&w.desk).unwrap().pushed);
    assert!(!lock.exists());
}
