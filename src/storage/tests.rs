use super::*;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

/// A stand-in for an S3 bucket: PUT, GET and HEAD of whole objects, one request per connection.
/// It refuses unsigned requests and uploads whose bytes do not match the signed hash, as R2 does.
#[derive(Clone, Default)]
pub(crate) struct Bucket {
    pub objects: Arc<Mutex<HashMap<String, Vec<u8>>>>,
    pub hashes: Arc<Mutex<HashMap<String, String>>>,
    pub log: Arc<Mutex<Vec<String>>>,
}
pub(crate) fn bucket() -> (Bucket, String) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let state = Bucket::default();
    let shared = state.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap_or(0) == 0 {
                continue;
            }
            let mut parts = line.split_whitespace();
            let (method, path) = (
                parts.next().unwrap().to_owned(),
                parts.next().unwrap().to_owned(),
            );
            let mut headers = HashMap::new();
            loop {
                let mut header = String::new();
                reader.read_line(&mut header).unwrap();
                let Some((name, value)) = header.trim().split_once(':') else {
                    break;
                };
                headers.insert(name.to_ascii_lowercase(), value.trim().to_owned());
            }
            let mut body = vec![
                0;
                headers
                    .get("content-length")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0)
            ];
            reader.read_exact(&mut body).unwrap();
            shared.log.lock().unwrap().push(format!("{method} {path}"));
            // Check the signature for real, as a bucket would, against the address as sent.
            let mut to_sign: Vec<(String, String)> =
                ["host", "x-amz-content-sha256", "x-amz-date", META]
                    .iter()
                    .filter_map(|name| Some((name.to_string(), headers.get(*name)?.clone())))
                    .collect();
            to_sign.sort();
            let plain = percent_encoding::percent_decode_str(&path)
                .decode_utf8()
                .unwrap()
                .into_owned();
            let expected = authorization(
                "key-id",
                "secret",
                "auto",
                &method,
                &plain,
                &to_sign,
                headers
                    .get("x-amz-content-sha256")
                    .map_or("", String::as_str),
            );
            let signed = headers.get("authorization") == Some(&expected);
            let meta = headers.get(META).cloned();
            let mut objects = shared.objects.lock().unwrap();
            let (status, payload): (&str, Vec<u8>) = if !signed {
                ("403 Forbidden", b"unsigned".to_vec())
            } else {
                match method.as_str() {
                    "PUT"
                        if headers.get("x-amz-content-sha256")
                            == Some(&hex(&Sha256::digest(&body))) =>
                    {
                        objects.insert(plain.clone(), body);
                        if let Some(meta) = meta {
                            shared.hashes.lock().unwrap().insert(plain.clone(), meta);
                        }
                        ("200 OK", Vec::new())
                    }
                    "PUT" => ("400 Bad Request", b"XAmzContentSHA256Mismatch".to_vec()),
                    "GET" | "HEAD" => match objects.get(&plain) {
                        Some(bytes) => ("200 OK", bytes.clone()),
                        None => ("404 Not Found", Vec::new()),
                    },
                    _ => ("405 Method Not Allowed", Vec::new()),
                }
            };
            drop(objects);
            let kept = shared
                .hashes
                .lock()
                .unwrap()
                .get(&plain)
                .map(|h| format!("{META}: {h}\r\n"))
                .unwrap_or_default();
            write!(
                stream,
                "HTTP/1.1 {status}\r\n{kept}Content-Length: {}\r\nConnection: close\r\n\r\n",
                payload.len()
            )
            .unwrap();
            if method != "HEAD" {
                stream.write_all(&payload).unwrap();
            }
        }
    });
    (state, endpoint)
}
pub(crate) fn store(endpoint: &str) -> Store {
    Store::with(
        Config {
            rclone: None,
            endpoint: endpoint.into(),
            bucket: "books".into(),
            prefix: "files/".into(),
            region: "auto".into(),
        },
        "key-id".into(),
        "secret".into(),
    )
    .unwrap()
}
/// A library with one record whose file is on this machine.
fn library(tmp: &Path, text: &str) -> (PathBuf, PathBuf) {
    let root = tmp.join("Library");
    fs::create_dir_all(crate::library::capture::folder(
        &root,
        crate::library::capture::SOURCES,
    ))
    .unwrap();
    fs::create_dir_all(crate::library::capture::folder(
        &root,
        crate::library::capture::FILES,
    ))
    .unwrap();
    let record = root.join("sources/the-orchard-0123456789abcdef0123.md");
    fs::write(
        &record,
        "---\ntype: leafdesk-source\nid: 0123\ntitle: 'The Orchard: a year'\nsource: zotero\nattachment: ../files/the-orchard-0123456789abcdef0123.md\ntags:\n- trees\n---\n\n# The Orchard\n\nMy own note.\n",
    )
    .unwrap();
    fs::write(root.join("files/the-orchard-0123456789abcdef0123.md"), text).unwrap();
    (root, record)
}

#[test]
fn signature_matches_the_published_example() {
    // "GET Object" from Amazon's Signature Version 4 examples for S3.
    let headers = [
        ("host", "examplebucket.s3.amazonaws.com"),
        ("range", "bytes=0-9"),
        ("x-amz-content-sha256", EMPTY),
        ("x-amz-date", "20130524T000000Z"),
    ]
    .map(|(name, value)| (name.to_owned(), value.to_owned()));
    let header = authorization(
        "AKIAIOSFODNN7EXAMPLE",
        "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
        "us-east-1",
        "GET",
        "/test.txt",
        &headers,
        EMPTY,
    );
    assert_eq!(
        header,
        "AWS4-HMAC-SHA256 Credential=AKIAIOSFODNN7EXAMPLE/20130524/us-east-1/s3/aws4_request,SignedHeaders=host;range;x-amz-content-sha256;x-amz-date,Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"
    );
    assert_eq!(timestamp(1_369_353_600), "20130524T000000Z");
    assert_eq!(timestamp(951_827_696), "20000229T123456Z");
    assert_eq!(
        uri_encode("/books/files/café & co.pdf", true),
        "/books/files/caf%C3%A9%20%26%20co.pdf"
    );
}

#[test]
fn a_file_is_stored_evicted_and_fetched_back_whole() {
    let tmp = tempfile::tempdir().unwrap();
    let text = "# The Orchard\n\nApples, mostly.\n";
    let (root, record) = library(tmp.path(), text);
    let (bucket, endpoint) = bucket();
    let store = store(&endpoint);
    let file = root.join("files/the-orchard-0123456789abcdef0123.md");

    // Nothing may be removed before it is stored.
    let entry = Entry::read(&record).unwrap();
    assert_eq!((entry.place(), &entry.stored), (Place::Here, &None));
    assert!(evict_one(&store, &entry).is_err() && file.is_file());

    let stored = push(&store, entries(&root).unwrap(), |_| {});
    assert_eq!(
        (stored.done, stored.already, stored.problems.len()),
        (1, 0, 0)
    );
    assert_eq!(
        bucket.objects.lock().unwrap()["/books/files/the-orchard-0123456789abcdef0123.md"],
        text.as_bytes()
    );
    // The record now says what is stored, and everything else in it is as it was.
    let after = fs::read_to_string(&record).unwrap();
    assert!(after.contains(&format!(
        "attachment_sha256: {}\nattachment_size: {}\n---\n",
        file_sha(&file).unwrap(),
        text.len()
    )));
    assert!(after.contains("title: 'The Orchard: a year'") && after.ends_with("\nMy own note.\n"));
    assert!(crate::library::capture::reading_path(&record).is_some());
    // A second push sends nothing.
    let puts = |b: &Bucket| {
        b.log
            .lock()
            .unwrap()
            .iter()
            .filter(|l| l.starts_with("PUT"))
            .count()
    };
    let again = push(&store, entries(&root).unwrap(), |_| {});
    assert_eq!((again.done, again.already, puts(&bucket)), (0, 1, 1));
    assert_eq!(fs::read_to_string(&record).unwrap(), after);

    let gone = evict(&store, entries(&root).unwrap(), |_| {});
    assert_eq!((gone.done, gone.bytes), (1, text.len() as u64));
    assert!(!file.exists());
    assert_eq!(Entry::read(&record).unwrap().place(), Place::Away);

    // Opening the record brings the file back.
    let fetched = fetch(&store, entries(&root).unwrap(), |_| {});
    assert_eq!((fetched.done, fetched.problems.len()), (1, 0));
    assert_eq!(fs::read_to_string(&file).unwrap(), text);
}

#[test]
fn nothing_is_evicted_unless_storage_has_the_same_file() {
    let tmp = tempfile::tempdir().unwrap();
    let (root, record) = library(tmp.path(), "first words\n");
    let (bucket, endpoint) = bucket();
    let store = store(&endpoint);
    let file = root.join("files/the-orchard-0123456789abcdef0123.md");
    push(&store, entries(&root).unwrap(), |_| {});

    // Edited since it was stored.
    fs::write(&file, "other words\n").unwrap();
    assert!(evict_one(&store, &Entry::read(&record).unwrap()).is_err() && file.is_file());
    // Pushing again stores the new text, and then it may go.
    assert_eq!(push(&store, entries(&root).unwrap(), |_| {}).done, 1);
    // Lost from the bucket.
    bucket.objects.lock().unwrap().clear();
    assert!(evict_one(&store, &Entry::read(&record).unwrap()).is_err() && file.is_file());
    assert_eq!(push(&store, entries(&root).unwrap(), |_| {}).done, 1);
    assert!(evict_one(&store, &Entry::read(&record).unwrap()).is_ok());

    // A damaged download is refused and leaves nothing behind.
    *bucket.objects.lock().unwrap().values_mut().next().unwrap() = b"damaged".to_vec();
    let outcome = fetch(&store, entries(&root).unwrap(), |_| {});
    assert_eq!((outcome.done, outcome.problems.len()), (0, 1));
    assert!(
        !file.exists()
            && fs::read_dir(crate::library::capture::folder(
                &root,
                crate::library::capture::FILES
            ))
            .unwrap()
            .count()
                == 0
    );
}

#[cfg(unix)]
#[test]
fn books_read_in_place_are_left_alone() {
    let tmp = tempfile::tempdir().unwrap();
    let (root, record) = library(tmp.path(), "x");
    let file = root.join("files/the-orchard-0123456789abcdef0123.md");
    let original = tmp.path().join("my-own-copy.md");
    fs::rename(&file, &original).unwrap();
    std::os::unix::fs::symlink(&original, &file).unwrap();
    let (bucket, endpoint) = bucket();
    let store = store(&endpoint);
    assert_eq!(Entry::read(&record).unwrap().place(), Place::InPlace);
    for outcome in [
        push(&store, entries(&root).unwrap(), |_| {}),
        evict(&store, entries(&root).unwrap(), |_| {}),
        fetch(&store, entries(&root).unwrap(), |_| {}),
    ] {
        assert_eq!(outcome, Outcome::default());
    }
    assert!(original.is_file() && bucket.log.lock().unwrap().is_empty());
}

#[test]
fn opening_a_record_fetches_its_file_only_when_it_is_away() {
    let tmp = tempfile::tempdir().unwrap();
    let (root, record) = library(tmp.path(), "# The Orchard\n\nApples.\n");
    // File here: the record opens its file. No storage is needed for that.
    let file = root.join("files/the-orchard-0123456789abcdef0123.md");
    assert_eq!(ensure_local(&record).unwrap(), file);
    assert_eq!(ensure_local(&file).unwrap(), file);
    let other = tmp.path().join("loose.md");
    assert_eq!(ensure_local(&other).unwrap(), other);
    // The settings file round-trips, and a library without one has no store.
    assert!(Store::open(&root).unwrap().is_none());
    let mut out = Vec::new();
    let args = [
        "set",
        "--r2-account",
        "abc123",
        "--bucket",
        "books",
        "--library",
        root.to_str().unwrap(),
    ]
    .map(OsString::from);
    run("storage", &args, &mut out).unwrap();
    assert_eq!(
        Config::load(&root).unwrap().unwrap(),
        Config {
            rclone: None,
            endpoint: "https://abc123.r2.cloudflarestorage.com".into(),
            bucket: "books".into(),
            prefix: "files/".into(),
            region: "auto".into()
        }
    );
    let mut out = Vec::new();
    run(
        "files",
        &["status", "--library", root.to_str().unwrap()].map(OsString::from),
        &mut out,
    )
    .unwrap();
    let out = String::from_utf8(out).unwrap();
    assert!(
        out.contains("1 files on this machine") && out.contains("of which 1 not yet stored"),
        "{out}"
    );
}

#[test]
fn a_stale_list_still_opens_a_work_after_its_file_comes_or_goes() {
    let tmp = tempfile::tempdir().unwrap();
    let (root, record) = library(tmp.path(), "# The Orchard\n\nApples.\n");
    let (_bucket, endpoint) = bucket();
    fs::write(
        root.join("storage.json"),
        format!(r#"{{"endpoint":"{endpoint}","bucket":"books","prefix":"files/"}}"#),
    )
    .unwrap();
    let store = store(&endpoint);
    let file = root.join("files/the-orchard-0123456789abcdef0123.md");
    push(&store, entries(&root).unwrap(), |_| {});
    evict(&store, entries(&root).unwrap(), |_| {});
    // Reached through the record or through the file's old path, the file is fetched. Keys come
    // from the environment here, as under dotenvx.
    unsafe {
        std::env::set_var(KEY_ID, "key-id");
        std::env::set_var(SECRET, "secret");
    }
    assert_eq!(ensure_local(&file).unwrap(), file);
    assert!(file.is_file());
    evict(&store, entries(&root).unwrap(), |_| {});
    assert_eq!(ensure_local(&record).unwrap(), file);
    assert!(file.is_file());
    // A list drawn while the file was away names the record; it now opens the file.
    assert_eq!(ensure_local(&record).unwrap(), file);
}

#[test]
fn a_different_file_under_the_same_name_is_never_replaced_or_trusted() {
    let tmp = tempfile::tempdir().unwrap();
    let (root, record) = library(tmp.path(), "mine: twelve\n");
    let (bucket, endpoint) = bucket();
    let store = store(&endpoint);
    let key = "/books/files/the-orchard-0123456789abcdef0123.md".to_owned();
    // Another library has stored a file of the same name and the same length.
    bucket
        .objects
        .lock()
        .unwrap()
        .insert(key.clone(), b"theirs: 12..\n".to_vec());
    bucket
        .hashes
        .lock()
        .unwrap()
        .insert(key.clone(), "f".repeat(64));
    let outcome = push(&store, entries(&root).unwrap(), |_| {});
    assert_eq!((outcome.done, outcome.problems.len()), (0, 1));
    assert!(outcome.problems[0].contains("was not replaced"));
    assert_eq!(bucket.objects.lock().unwrap()[&key], b"theirs: 12..\n");
    assert!(Entry::read(&record).unwrap().stored.is_none());

    // And once ours is stored, a same-sized stranger in its place does not let ours be evicted.
    bucket.objects.lock().unwrap().clear();
    bucket.hashes.lock().unwrap().clear();
    assert_eq!(push(&store, entries(&root).unwrap(), |_| {}).done, 1);
    bucket
        .objects
        .lock()
        .unwrap()
        .insert(key.clone(), b"theirs: 12..\n".to_vec());
    bucket.hashes.lock().unwrap().insert(key, "f".repeat(64));
    assert!(evict_one(&store, &Entry::read(&record).unwrap()).is_err());
    assert!(
        root.join("files/the-orchard-0123456789abcdef0123.md")
            .is_file()
    );
}

#[test]
fn names_with_spaces_and_accents_are_signed_and_addressed_correctly() {
    let tmp = tempfile::tempdir().unwrap();
    let (_bucket, endpoint) = bucket();
    let store = store(&endpoint);
    let file = tmp.path().join("in.md");
    fs::write(&file, "café").unwrap();
    let name = "le café & the orchard (2nd).md";
    store.put(name, &file, &file_sha(&file).unwrap()).unwrap();
    assert_eq!(
        store.head(name).unwrap(),
        Some((5, Some(file_sha(&file).unwrap())))
    );
    let back = tmp.path().join("out.md");
    store
        .get(name, &back, Some(&file_sha(&file).unwrap()))
        .unwrap();
    assert_eq!(fs::read_to_string(back).unwrap(), "café");
}

#[test]
fn changing_where_files_are_stored_needs_saying_so() {
    let tmp = tempfile::tempdir().unwrap();
    let (root, record) = library(tmp.path(), "x");
    let lib = root.to_str().unwrap().to_owned();
    let set = |args: &[&str]| {
        let mut all: Vec<OsString> = args.iter().map(OsString::from).collect();
        all.extend(["--library".into(), lib.clone().into()]);
        run("storage", &all, &mut Vec::new())
    };
    set(&[
        "set",
        "--r2-account",
        "abc",
        "--bucket",
        "books",
        "--prefix",
        "shelf",
    ])
    .unwrap();
    // Leaving a setting out keeps it.
    set(&["set", "--region", "weur"]).unwrap();
    let config = Config::load(&root).unwrap().unwrap();
    assert_eq!(
        (
            config.prefix.as_str(),
            config.bucket.as_str(),
            config.region.as_str()
        ),
        ("shelf/", "books", "weur")
    );
    // Once files are stored there, moving is refused unless the files have been moved too.
    Entry::read(&record)
        .unwrap()
        .mark(&"a".repeat(64), 1)
        .unwrap();
    assert!(set(&["set", "--bucket", "elsewhere"]).is_err());
    assert_eq!(Config::load(&root).unwrap().unwrap().bucket, "books");
    set(&["set", "--bucket", "elsewhere", "--moved"]).unwrap();
    assert_eq!(Config::load(&root).unwrap().unwrap().bucket, "elsewhere");
}

/// The same life cycle through rclone, with a plain folder standing in for Google Drive.
/// Skipped where rclone is not installed.
#[test]
fn files_go_through_rclone_to_any_place_it_knows() {
    if rclone_program().is_err() {
        eprintln!("rclone is not installed; skipped");
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let text = "# The Orchard\n\nApples, mostly.\n";
    let (root, record) = library(tmp.path(), text);
    let far = tmp.path().join("drive/Leafdesk/files");
    let lib = root.to_str().unwrap();
    let mut out = Vec::new();
    run(
        "storage",
        &["set", "--rclone", far.to_str().unwrap(), "--library", lib].map(OsString::from),
        &mut out,
    )
    .unwrap();
    let saved = fs::read_to_string(root.join("storage.json")).unwrap();
    assert!(
        saved.contains("\"rclone\"") && !saved.contains("endpoint"),
        "{saved}"
    );
    let store = Store::open(&root).unwrap().unwrap();
    let file = root.join("files/the-orchard-0123456789abcdef0123.md");
    let name = "the-orchard-0123456789abcdef0123.md";

    assert_eq!(store.head(name).unwrap(), None);
    assert_eq!(push(&store, entries(&root).unwrap(), |_| {}).done, 1);
    assert_eq!(fs::read_to_string(far.join(name)).unwrap(), text);
    assert_eq!(push(&store, entries(&root).unwrap(), |_| {}).already, 1);
    assert_eq!(evict(&store, entries(&root).unwrap(), |_| {}).done, 1);
    assert!(!file.exists());
    // Opening fetches it back, with no keys of any kind.
    assert_eq!(ensure_local(&record).unwrap(), file);
    assert_eq!(fs::read_to_string(&file).unwrap(), text);

    // A different file under the name at the far end: not replaced, and ours is not let go.
    fs::write(far.join(name), "someone else's words, same name\n").unwrap();
    assert!(evict_one(&store, &Entry::read(&record).unwrap()).is_err() && file.is_file());
    fs::write(&file, "edited here too\n").unwrap();
    let outcome = push(&store, entries(&root).unwrap(), |_| {});
    assert!(
        outcome.problems[0].contains("was not replaced"),
        "{outcome:?}"
    );
    // A damaged file at the far end is not brought in.
    fs::remove_file(&file).unwrap();
    assert!(fetch_one(&store, &Entry::read(&record).unwrap()).is_err());
    assert!(
        !file.exists()
            && fs::read_dir(crate::library::capture::folder(
                &root,
                crate::library::capture::FILES
            ))
            .unwrap()
            .count()
                == 0
    );

    // A place made up on the spot is refused, whoever wrote it into storage.json.
    for bad in [":sftp,host=example.org:books", "-o:x", "relative/folder"] {
        assert!(check_remote(bad).is_err(), "{bad}");
    }
    assert!(check_remote("gdrive:Leafdesk/files").is_ok());
}

/// A library made before folder names were lower-case still opens, stores and fetches.
#[test]
fn a_library_with_the_older_capitalised_folders_still_works() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("Old");
    fs::create_dir_all(root.join("Sources")).unwrap();
    fs::create_dir_all(root.join("Files")).unwrap();
    let record = root.join("Sources/old-0123456789abcdef0123.md");
    fs::write(
        &record,
        "---\ntype: leafdesk-source\nid: '1'\ntitle: Old\nsource: zotero\nattachment: ../Files/old-0123456789abcdef0123.md\n---\n\n# Old\n",
    )
    .unwrap();
    let file = root.join("Files/old-0123456789abcdef0123.md");
    fs::write(&file, "old words\n").unwrap();
    assert_eq!(
        crate::library::capture::reading_path(&record),
        Some(file.clone())
    );
    assert_eq!(
        crate::library::capture::managed_record(&file),
        Some(record.clone())
    );
    let (_bucket, endpoint) = bucket();
    let store = store(&endpoint);
    assert_eq!(push(&store, entries(&root).unwrap(), |_| {}).done, 1);
    assert_eq!(evict(&store, entries(&root).unwrap(), |_| {}).done, 1);
    assert_eq!(fetch(&store, entries(&root).unwrap(), |_| {}).done, 1);
    assert_eq!(fs::read_to_string(&file).unwrap(), "old words\n");
}

/// A record whose PDF is in storage is known as a PDF, and as its record once the file is here.
#[test]
fn a_book_kept_in_storage_is_known_by_its_kind() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("Library");
    fs::create_dir_all(root.join("sources")).unwrap();
    fs::create_dir_all(root.join("files")).unwrap();
    let record = root.join("sources/paper-0123456789abcdef0123.md");
    fs::write(&record, "---\ntype: leafdesk-source\nid: '1'\ntitle: Paper\nsource: zotero\nattachment: ../files/paper-0123456789abcdef0123.pdf\n---\n\n# Paper\n").unwrap();
    assert_eq!(crate::library::capture::stored_format(&record), Some("PDF"));
    fs::write(root.join("files/paper-0123456789abcdef0123.pdf"), b"%PDF").unwrap();
    assert_eq!(crate::library::capture::stored_format(&record), None);
}

/// Many files at once, each with an extra file of its work: all stored, freed and brought back.
#[test]
fn many_files_move_at_once_with_their_extra_files() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("Library");
    fs::create_dir_all(root.join("sources")).unwrap();
    fs::create_dir_all(root.join("files")).unwrap();
    for n in 0..14 {
        let stem = format!("work-{n:02}-0123456789abcdef0123");
        fs::write(
            root.join(format!("sources/{stem}.md")),
            format!("---\ntype: leafdesk-source\nid: '{n}'\ntitle: Work {n}\nsource: zotero\nattachment: ../files/{stem}.pdf\n---\n\n# Work {n}\n\n- [scan](<../files/{stem}--scan.djvu>)\n- [elsewhere](https://example.org/x)\n"),
        )
        .unwrap();
        fs::write(root.join(format!("files/{stem}.pdf")), format!("pdf {n}")).unwrap();
        fs::write(
            root.join(format!("files/{stem}--scan.djvu")),
            format!("djvu {n}"),
        )
        .unwrap();
    }
    let all = entries(&root).unwrap();
    assert_eq!(
        (all.len(), all.iter().filter(|e| e.extra).count()),
        (28, 14)
    );
    let (bucket, endpoint) = bucket();
    let store = store(&endpoint);
    let stored = push(&store, entries(&root).unwrap(), |_| {});
    assert_eq!((stored.done, stored.problems.len()), (28, 0), "{stored:?}");
    assert_eq!(bucket.objects.lock().unwrap().len(), 28);
    let freed = evict(&store, entries(&root).unwrap(), |_| {});
    assert_eq!((freed.done, freed.problems.len()), (28, 0), "{freed:?}");
    assert_eq!(fs::read_dir(root.join("files")).unwrap().count(), 0);
    let back = fetch(&store, entries(&root).unwrap(), |_| {});
    assert_eq!((back.done, back.problems.len()), (28, 0), "{back:?}");
    assert_eq!(
        fs::read_to_string(root.join("files/work-07-0123456789abcdef0123--scan.djvu")).unwrap(),
        "djvu 7"
    );
    // An extra file whose copy in storage differs is not let go.
    bucket.objects.lock().unwrap().insert(
        "/books/files/work-03-0123456789abcdef0123--scan.djvu".into(),
        b"other".to_vec(),
    );
    bucket.hashes.lock().unwrap().insert(
        "/books/files/work-03-0123456789abcdef0123--scan.djvu".into(),
        "f".repeat(64),
    );
    let freed = evict(&store, entries(&root).unwrap(), |_| {});
    assert_eq!((freed.done, freed.problems.len()), (27, 1), "{freed:?}");
    assert!(
        root.join("files/work-03-0123456789abcdef0123--scan.djvu")
            .is_file()
    );
}
