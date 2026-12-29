//! Large files in storage the reader owns. A bucket (Cloudflare R2, or anything that speaks the
//! S3 protocol), or any place rclone can reach such as a Google Drive folder, holds every file of
//! the library; `files/` on this machine is a cache of it. A
//! record whose file is not here is fetched when it is opened, and a file that is safely stored
//! can be evicted to free the disk.
//!
//! The Markdown records are the list of what exists: a record that has been stored carries the
//! file's hash and size, so no separate database says what is in the bucket.
use crate::RealPath as _;
use anyhow::{Context, Result, bail, ensure};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[cfg(any(test, feature = "test-support"))]
pub mod testing;
#[cfg(test)]
mod tests;

const CONFIG: &str = "storage.json";
const KEY_ID: &str = "LEAFDESK_STORAGE_ACCESS_KEY_ID";
const SECRET: &str = "LEAFDESK_STORAGE_SECRET_ACCESS_KEY";

/// Where the library's files are kept. Lives in the library folder, in Git with the records.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Config {
    /// A place rclone knows, such as `gdrive:Leafdesk/files`. When set, files go through the
    /// reader's own rclone and the bucket settings below are not used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rclone: Option<String>,
    /// For R2: `https://<account id>.r2.cloudflarestorage.com`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub endpoint: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub bucket: String,
    /// Folder inside the bucket, such as `files/`. May be empty.
    #[serde(default)]
    pub prefix: String,
    #[serde(default = "auto")]
    pub region: String,
}
fn auto() -> String {
    "auto".into()
}
impl Config {
    pub fn load(root: &Path) -> Result<Option<Self>> {
        match fs::read(root.join(CONFIG)) {
            Ok(bytes) => Ok(Some(
                serde_json::from_slice(&bytes).context("storage.json is not readable")?,
            )),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
    fn save(&self, root: &Path) -> Result<()> {
        write_atomic(
            &root.join(CONFIG),
            (serde_json::to_string_pretty(self)? + "\n").as_bytes(),
        )
    }
    /// Where files are kept, for showing and for telling one place from another.
    fn place(&self) -> String {
        match &self.rclone {
            Some(remote) => remote.clone(),
            None => format!("{}/{}/{}", self.endpoint, self.bucket, self.prefix),
        }
    }
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    fn keychain_account(&self) -> String {
        format!("{}/{}", self.endpoint, self.bucket)
    }
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().context("No parent folder")?)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
pub fn file_sha(path: &Path) -> Result<String> {
    let mut digest = Sha256::new();
    std::io::copy(&mut File::open(path)?, &mut digest)?;
    Ok(hex(&digest.finalize()))
}
fn hmac(key: &[u8], text: &str) -> Vec<u8> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("any key length");
    mac.update(text.as_bytes());
    mac.finalize().into_bytes().to_vec()
}
/// Seconds since 1970 as `20130524T000000Z`.
fn timestamp(seconds: u64) -> String {
    let (days, rest) = (seconds / 86400, seconds % 86400);
    // Civil date from a day count (Howard Hinnant's algorithm).
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}{month:02}{day:02}T{:02}{:02}{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}
fn uri_encode(text: &str, keep_slash: bool) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (b as char).to_string()
            }
            b'/' if keep_slash => "/".into(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// An AWS Signature Version 4 `Authorization` header. `headers` must include `host` and
/// `x-amz-date`, with lower-case names.
fn authorization(
    key_id: &str,
    secret: &str,
    region: &str,
    method: &str,
    path: &str,
    headers: &[(String, String)],
    payload_hash: &str,
) -> String {
    let mut headers = headers.to_vec();
    headers.sort();
    let when = &headers
        .iter()
        .find(|(name, _)| name == "x-amz-date")
        .expect("dated request")
        .1;
    let day = &when[..8];
    let signed = headers
        .iter()
        .map(|(name, _)| name.as_str())
        .collect::<Vec<_>>()
        .join(";");
    let canonical = format!(
        "{method}\n{}\n\n{}\n{signed}\n{payload_hash}",
        uri_encode(path, true),
        headers
            .iter()
            .map(|(name, value)| format!("{name}:{}\n", value.trim()))
            .collect::<String>()
    );
    let scope = format!("{day}/{region}/s3/aws4_request");
    let to_sign = format!(
        "AWS4-HMAC-SHA256\n{when}\n{scope}\n{}",
        hex(&Sha256::digest(canonical.as_bytes()))
    );
    let mut key = hmac(format!("AWS4{secret}").as_bytes(), day);
    for part in [region, "s3", "aws4_request"] {
        key = hmac(&key, part);
    }
    format!(
        "AWS4-HMAC-SHA256 Credential={key_id}/{scope},SignedHeaders={signed},Signature={}",
        hex(&hmac(&key, &to_sign))
    )
}

/// The keys to the bucket: from the environment, else from the macOS keychain.
fn credentials(config: &Config) -> Result<(String, String)> {
    if let (Ok(id), Ok(secret)) = (std::env::var(KEY_ID), std::env::var(SECRET))
        && !id.is_empty()
        && !secret.is_empty()
    {
        return Ok((id, secret));
    }
    #[cfg(target_os = "macos")]
    if let Ok(found) = std::process::Command::new("/usr/bin/security")
        .args(["find-generic-password", "-s", "Leafdesk storage", "-a"])
        .arg(config.keychain_account())
        .arg("-w")
        .output()
        && found.status.success()
        && let Some((id, secret)) = String::from_utf8_lossy(&found.stdout)
            .trim()
            .split_once(':')
    {
        return Ok((id.to_owned(), secret.to_owned()));
    }
    let _ = config;
    bail!(
        "No storage keys. Set {KEY_ID} and {SECRET}, or save them once with `leafdesk storage login`."
    )
}

/// The reader's rclone program and the place it is to keep files.
struct Rclone {
    program: PathBuf,
    remote: String,
}
/// rclone, from the usual places: an app started from the Dock has a short PATH.
fn rclone_program() -> Result<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .chain(["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"].map(PathBuf::from))
        .map(|dir| dir.join(format!("rclone{}", std::env::consts::EXE_SUFFIX)))
        .find(|p| p.is_file())
        .context("This library keeps its files through rclone, which is not installed. See https://rclone.org/install/")
}
/// A named rclone remote with a folder (`gdrive:Leafdesk/files`) or a plain folder. Remotes made
/// up on the spot (`:sftp,host=…:`) are refused: storage.json travels with the library, and must
/// not be able to send files anywhere the reader has not set up.
fn check_remote(remote: &str) -> Result<()> {
    let named = remote.split_once(':').is_some_and(|(name, _)| {
        !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ' ' | '+' | '@'))
            && !name.starts_with('-')
    });
    ensure!(
        (named || Path::new(remote).is_absolute()) && !remote.contains(['\n', '\r']),
        "The rclone place must look like NAME:folder, with NAME one of `rclone listremotes`."
    );
    Ok(())
}
impl Rclone {
    fn at(&self, name: &str) -> String {
        format!("{}/{name}", self.remote.trim_end_matches('/'))
    }
    fn command(&self) -> std::process::Command {
        let mut command = crate::quiet(&self.program);
        command.stdin(std::process::Stdio::null());
        command
    }
    fn head(&self, name: &str) -> Result<Option<(u64, Option<String>)>> {
        let found = self
            .command()
            .args(["lsjson", "--stat", "--hash", "--hash-type", "sha256"])
            .arg(self.at(name))
            .output()
            .context("Could not run rclone")?;
        let said = String::from_utf8_lossy(&found.stderr);
        if !found.status.success() {
            // rclone: 3 is "directory not found", 4 is "file not found".
            if matches!(found.status.code(), Some(3 | 4)) || said.contains("not found") {
                return Ok(None);
            }
            bail!("rclone could not look for {name}: {}", last_line(&said));
        }
        let entry: serde_json::Value =
            serde_json::from_slice(&found.stdout).context("rclone gave an unreadable answer")?;
        if entry.is_null() || entry["IsDir"].as_bool() == Some(true) {
            return Ok(None);
        }
        Ok(Some((
            entry["Size"].as_u64().context("rclone gave no size")?,
            entry["Hashes"]["sha256"].as_str().map(str::to_owned),
        )))
    }
    fn put(&self, name: &str, file: &Path, sha: &str) -> Result<()> {
        let sent = self
            .command()
            .args(["copyto", "--checksum"])
            .arg(file)
            .arg(self.at(name))
            .output()
            .context("Could not run rclone")?;
        ensure!(
            sent.status.success(),
            "rclone could not store {name}: {}",
            last_line(&String::from_utf8_lossy(&sent.stderr))
        );
        // Trust nothing: ask the far end what it now holds.
        let size = fs::metadata(file)?.len();
        match self.head(name)? {
            Some((there, Some(hash))) if there == size && hash == sha => Ok(()),
            Some((_, None)) => bail!(
                "{name} was sent, but this kind of storage cannot say what it holds (no SHA-256), so it cannot be relied on"
            ),
            _ => bail!("{name} was sent but storage does not hold the same file"),
        }
    }
    fn get(&self, name: &str, target: &Path, expected_sha: Option<&str>) -> Result<()> {
        let mut child = self
            .command()
            .arg("cat")
            .arg(self.at(name))
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .context("Could not run rclone")?;
        // Download to a holding file first: only a whole file, from a run that ended well,
        // takes its place.
        let dir = target.parent().context("No parent folder")?;
        fs::create_dir_all(dir)?;
        let holding = tempfile::Builder::new().prefix(".fetch-").tempdir_in(dir)?;
        let part = holding.path().join("file");
        let copied = download(
            child.stdout.take().context("No output from rclone")?,
            &part,
            expected_sha,
        );
        let mut said = String::new();
        if let Some(mut stderr) = child.stderr.take() {
            let _ = stderr.read_to_string(&mut said);
        }
        let ended = child.wait()?;
        ensure!(
            ended.success(),
            "rclone could not fetch {name}: {}",
            last_line(&said)
        );
        copied.with_context(|| format!("{name} could not be fetched"))?;
        fs::rename(&part, target)?;
        Ok(())
    }
}
fn last_line(text: &str) -> String {
    text.lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("no reason given")
        .trim()
        .to_owned()
}

pub struct Store {
    rclone: Option<Rclone>,
    config: Config,
    key_id: String,
    secret: String,
    agent: ureq::Agent,
}
impl Store {
    /// The library's store, or `None` when the library has none set up.
    pub fn open(root: &Path) -> Result<Option<Self>> {
        let Some(config) = Config::load(root)? else {
            return Ok(None);
        };
        if config.rclone.is_some() {
            return Ok(Some(Self::with(config, String::new(), String::new())?));
        }
        let (key_id, secret) = credentials(&config)?;
        Ok(Some(Self::with(config, key_id, secret)?))
    }
    fn with(config: Config, key_id: String, secret: String) -> Result<Self> {
        let rclone = match &config.rclone {
            Some(remote) => {
                check_remote(remote)?;
                Some(Rclone {
                    program: rclone_program()?,
                    remote: remote.clone(),
                })
            }
            None => None,
        };
        let agent = ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(20)))
            .timeout_recv_response(Some(Duration::from_secs(60)))
            // Long enough for a large book on a slow line; short enough that a dead one ends.
            .timeout_recv_body(Some(Duration::from_secs(1800)))
            .timeout_send_body(Some(Duration::from_secs(1800)))
            .http_status_as_error(false)
            .build()
            .new_agent();
        Ok(Self {
            rclone,
            config,
            key_id,
            secret,
            agent,
        })
    }
    /// The address of a file and the headers that authorise one request for it.
    fn signed(
        &self,
        method: &str,
        name: &str,
        payload_hash: &str,
        extra: &[(&str, &str)],
    ) -> Result<(String, Vec<(String, String)>)> {
        let endpoint =
            url::Url::parse(&self.config.endpoint).context("storage.json: bad endpoint")?;
        let mut host = endpoint
            .host_str()
            .context("storage.json: bad endpoint")?
            .to_owned();
        if let Some(port) = endpoint.port() {
            host = format!("{host}:{port}");
        }
        let path = format!("/{}/{}{name}", self.config.bucket, self.config.prefix);
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        let mut headers = vec![
            ("host".to_owned(), host.clone()),
            ("x-amz-content-sha256".to_owned(), payload_hash.to_owned()),
            ("x-amz-date".to_owned(), timestamp(now)),
        ];
        headers.extend(extra.iter().map(|(n, v)| (n.to_string(), v.to_string())));
        let auth = authorization(
            &self.key_id,
            &self.secret,
            &self.config.region,
            method,
            &path,
            &headers,
            payload_hash,
        );
        headers.remove(0);
        headers.push(("authorization".to_owned(), auth));
        Ok((
            format!("{}://{host}{}", endpoint.scheme(), uri_encode(&path, true)),
            headers,
        ))
    }
    /// The stored size of a file and the SHA-256 it was stored with, or `None` when the bucket
    /// does not have it.
    pub fn head(&self, name: &str) -> Result<Option<(u64, Option<String>)>> {
        if let Some(rclone) = &self.rclone {
            return rclone.head(name);
        }
        let (url, headers) = self.signed("HEAD", name, EMPTY, &[])?;
        let mut request = self.agent.head(&url);
        for (name, value) in headers {
            request = request.header(name, value);
        }
        let response = request.call().context("Could not reach storage")?;
        let header = |name: &str| Some(response.headers().get(name)?.to_str().ok()?.to_owned());
        match response.status().as_u16() {
            200 => Ok(Some((
                header("content-length")
                    .and_then(|v| v.parse().ok())
                    .context("Storage gave no size")?,
                header(META),
            ))),
            404 => Ok(None),
            code => bail!("Storage answered {code} for {name}. Check the bucket and the keys."),
        }
    }
    /// Upload a file. Its hash is signed, so the server can refuse damaged bytes, and is kept
    /// with the object, so a later check does not rest on size alone.
    pub fn put(&self, name: &str, file: &Path, sha: &str) -> Result<()> {
        if let Some(rclone) = &self.rclone {
            return rclone.put(name, file, sha);
        }
        let (url, headers) = self.signed("PUT", name, sha, &[(META, sha)])?;
        let mut request = self.agent.put(&url);
        for (name, value) in headers {
            request = request.header(name, value);
        }
        let mut response = request
            .send(File::open(file)?)
            .context("Could not reach storage")?;
        let code = response.status().as_u16();
        if code != 200 {
            let mut detail = String::new();
            let _ = response
                .body_mut()
                .as_reader()
                .take(600)
                .read_to_string(&mut detail);
            bail!("Storage refused {name} ({code}). {}", detail.trim());
        }
        Ok(())
    }
    /// Download a file to `target`, checking it against the hash its record gives before it
    /// takes its place.
    pub fn get(&self, name: &str, target: &Path, expected_sha: Option<&str>) -> Result<()> {
        if let Some(rclone) = &self.rclone {
            return rclone.get(name, target, expected_sha);
        }
        let (url, headers) = self.signed("GET", name, EMPTY, &[])?;
        let mut request = self.agent.get(&url);
        for (name, value) in headers {
            request = request.header(name, value);
        }
        let mut response = request.call().context("Could not reach storage")?;
        match response.status().as_u16() {
            200 => {}
            404 => bail!("{name} is not in storage"),
            code => bail!("Storage answered {code} for {name}. Check the bucket and the keys."),
        }
        download(response.body_mut().as_reader(), target, expected_sha)
            .with_context(|| format!("{name} could not be fetched"))?;
        Ok(())
    }
}
const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
const META: &str = "x-amz-meta-sha256";

/// How far the fetch for the book being opened has got: bytes here, and bytes expected (zero
/// when no fetch is under way). Read by the opening page; one book is opened at a time.
pub static FETCHED: AtomicU64 = AtomicU64::new(0);
pub static EXPECTED: AtomicU64 = AtomicU64::new(0);

/// Stream to a temporary file beside `target` and move it into place only if it is whole.
/// Returns the SHA-256.
pub fn download(mut from: impl Read, target: &Path, expected_sha: Option<&str>) -> Result<String> {
    let dir = target.parent().context("No parent folder")?;
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::Builder::new()
        .prefix(".fetch-")
        .tempfile_in(dir)?;
    let mut digest = Sha256::new();
    let mut buffer = [0; 65536];
    loop {
        let n = from.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        digest.update(&buffer[..n]);
        tmp.write_all(&buffer[..n])?;
        FETCHED.fetch_add(n as u64, Ordering::Relaxed);
    }
    let sha = hex(&digest.finalize());
    if let Some(expected) = expected_sha {
        ensure!(
            expected == sha,
            "it arrived damaged (its contents do not match the record)"
        );
    }
    tmp.as_file().sync_all()?;
    tmp.persist(target)?;
    Ok(sha)
}

/// What a record says about its file.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub record: PathBuf,
    /// The file's name in `files/` and in the bucket.
    pub name: String,
    /// Set once the file is stored: its SHA-256 and size in bytes.
    pub stored: Option<(String, u64)>,
    /// Another file of the work (a MOBI, a DjVu scan, a Word file), linked from the record's
    /// text rather than named as its attachment. Nothing about it is written into the record:
    /// storage is asked for its hash, and a copy is only let go when that matches.
    pub extra: bool,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    /// A copy in `files/` on this machine.
    Here,
    /// Not on this machine.
    Away,
    /// A link to a book that lives elsewhere on disk. Left alone: it is not ours to move.
    InPlace,
}
impl Entry {
    /// Read a record in `Sources/`. `None` for anything that is not a record with a file.
    pub fn read(record: &Path) -> Option<Self> {
        let name = record.file_name()?.to_str()?;
        if !crate::library::capture::is_folder(
            Some(record.parent()?.file_name()?),
            crate::library::capture::SOURCES,
        ) || !name.ends_with(".md")
            || name.ends_with(".notes.md")
        {
            return None;
        }
        let text = fs::read_to_string(record).ok()?;
        let (yaml, _) = text.strip_prefix("---\n")?.split_once("\n---\n")?;
        let meta: serde_yaml_ng::Value = serde_yaml_ng::from_str(yaml).ok()?;
        let file = Path::new(crate::library::capture::attachment_name(
            meta["attachment"].as_str()?,
        )?);
        let stored = match (
            meta["attachment_sha256"].as_str(),
            meta["attachment_size"].as_u64(),
        ) {
            (Some(sha), Some(size)) => Some((sha.to_owned(), size)),
            _ => None,
        };
        Some(Self {
            record: record.to_owned(),
            name: file.to_str()?.to_owned(),
            stored,
            extra: false,
        })
    }
    /// A record's attachment and every other file of the work its text links to in `files/`.
    pub fn read_all(record: &Path) -> Vec<Self> {
        let main = Self::read(record);
        let mut all: Vec<Self> = main.clone().into_iter().collect();
        let is_record = crate::library::capture::is_folder(
            record.parent().and_then(Path::file_name),
            crate::library::capture::SOURCES,
        ) && record.extension().is_some_and(|e| e == "md")
            && !record.to_string_lossy().ends_with(".notes.md");
        if !is_record {
            return all;
        }
        let Ok(text) = fs::read_to_string(record) else {
            return all;
        };
        let Some((_, body)) = text
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---\n"))
        else {
            return all;
        };
        // Links written as `](<../files/NAME>)` or `](../files/NAME)`.
        for piece in body.split("](").skip(1) {
            let target = match piece.strip_prefix('<') {
                Some(rest) => rest.split('>').next(),
                None => piece.split(')').next(),
            };
            let Some(name) = target.and_then(crate::library::capture::attachment_name) else {
                continue;
            };
            if all.iter().any(|e| e.name == name) {
                continue;
            }
            all.push(Self {
                record: record.to_owned(),
                name: name.to_owned(),
                stored: None,
                extra: true,
            });
        }
        all
    }
    pub fn file(&self) -> PathBuf {
        crate::library::capture::folder(
            self.record
                .parent()
                .and_then(Path::parent)
                .unwrap_or(Path::new(".")),
            crate::library::capture::FILES,
        )
        .join(&self.name)
    }
    pub fn place(&self) -> Place {
        match self.file().symlink_metadata() {
            Ok(meta) if meta.file_type().is_symlink() => Place::InPlace,
            Ok(_) => Place::Here,
            Err(_) => Place::Away,
        }
    }
    /// Note in the record that the file is stored, leaving the rest of the record as it is.
    fn mark(&mut self, sha: &str, size: u64) -> Result<()> {
        if self.extra {
            self.stored = Some((sha.to_owned(), size));
            return Ok(());
        }
        let text = fs::read_to_string(&self.record)?;
        let (yaml, body) = text
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---\n"))
            .context("Record has no header")?;
        let kept: Vec<&str> = yaml
            .lines()
            .filter(|l| !l.starts_with("attachment_sha256:") && !l.starts_with("attachment_size:"))
            .collect();
        write_atomic(
            &self.record,
            format!(
                "---\n{}\nattachment_sha256: {sha}\nattachment_size: {size}\n---\n{body}",
                kept.join("\n")
            )
            .as_bytes(),
        )?;
        self.stored = Some((sha.to_owned(), size));
        Ok(())
    }
}

/// Every record with a file, in name order.
pub fn entries(root: &Path) -> Result<Vec<Entry>> {
    let mut paths: Vec<PathBuf> = match fs::read_dir(crate::library::capture::folder(
        &root,
        crate::library::capture::SOURCES,
    )) {
        Ok(dir) => dir.filter_map(|e| Some(e.ok()?.path())).collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(e.into()),
    };
    paths.sort();
    Ok(paths.iter().flat_map(|p| Entry::read_all(p)).collect())
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Outcome {
    /// Files newly uploaded, fetched or evicted by this call.
    pub done: usize,
    pub bytes: u64,
    /// Files already where they should be.
    pub already: usize,
    pub problems: Vec<String>,
}

/// Upload one record's file if the bucket lacks it. Returns whether anything was sent.
pub fn push_one(store: &Store, entry: &mut Entry) -> Result<bool> {
    ensure!(
        entry.place() == Place::Here,
        "{} is not on this machine",
        entry.name
    );
    let file = entry.file();
    let (sha, size) = (file_sha(&file)?, fs::metadata(&file)?.len());
    let recorded = entry.stored.as_ref() == Some(&(sha.clone(), size));
    match store.head(&entry.name)? {
        // The bucket has exactly this file. Make sure the record says so.
        Some((there, Some(hash))) if there == size && hash == sha => {
            if !recorded {
                entry.mark(&sha, size)?;
            }
            return Ok(false);
        }
        // Something else is stored under this name. Replacing it is only right when it is the
        // file this record stored before, which has since been changed here.
        Some((_, hash)) => ensure!(
            entry
                .stored
                .as_ref()
                .is_some_and(|s| Some(&s.0) == hash.as_ref()),
            "storage already holds a different file called {}; it was not replaced",
            entry.name
        ),
        None => {}
    }
    store.put(&entry.name, &file, &sha)?;
    entry.mark(&sha, size)?;
    Ok(true)
}

/// Bring one record's file to this machine. Returns its path.
pub fn fetch_one(store: &Store, entry: &Entry) -> Result<PathBuf> {
    let file = entry.file();
    if entry.place() == Place::Away {
        let expected = match (&entry.stored, entry.extra) {
            (Some(stored), _) => Some(stored.0.clone()),
            // Another file of the work: storage says what it holds, and that is checked.
            (None, true) => Some(
                store
                    .head(&entry.name)?
                    .with_context(|| format!("{} is not in storage", entry.name))?
                    .1
                    .with_context(|| format!("storage cannot say what {} is", entry.name))?,
            ),
            (None, false) => None,
        };
        store.get(&entry.name, &file, expected.as_deref())?;
    }
    Ok(file)
}

/// Remove the local copy of a file, but only once the bucket verifiably has the same one.
pub fn evict_one(store: &Store, entry: &Entry) -> Result<u64> {
    ensure!(
        entry.place() == Place::Here,
        "{} is not a copy on this machine",
        entry.name
    );
    if entry.extra {
        let file = entry.file();
        let (sha, size) = (file_sha(&file)?, fs::metadata(&file)?.len());
        ensure!(
            store.head(&entry.name)? == Some((size, Some(sha))),
            "{} is not in storage as it is here; push it first",
            entry.name
        );
        fs::remove_file(&file)?;
        return Ok(size);
    }
    let (sha, size) = entry
        .stored
        .clone()
        .with_context(|| format!("{} has not been stored yet; push it first", entry.name))?;
    let file = entry.file();
    ensure!(
        fs::metadata(&file)?.len() == size && file_sha(&file)? == sha,
        "{} has changed since it was stored; push it first",
        entry.name
    );
    ensure!(
        store.head(&entry.name)? == Some((size, Some(sha))),
        "{} is not in storage as recorded; push it first",
        entry.name
    );
    fs::remove_file(&file)?;
    Ok(size)
}

/// How many files move at once. Most of the time goes on waiting for the far end.
const AT_ONCE: usize = 6;

fn each(
    entries: Vec<Entry>,
    act: impl Fn(&mut Entry) -> Result<Option<u64>> + Sync,
    mut progress: impl FnMut(&str),
) -> Outcome {
    let queue = std::sync::Mutex::new(entries.into_iter());
    let mut outcome = Outcome::default();
    std::thread::scope(|scope| {
        let (send, receive) = std::sync::mpsc::channel();
        for _ in 0..AT_ONCE {
            let (send, queue, act) = (send.clone(), &queue, &act);
            scope.spawn(move || {
                loop {
                    let Some(mut entry) = queue.lock().unwrap().next() else {
                        break;
                    };
                    let result = act(&mut entry);
                    if send.send((entry.name, result)).is_err() {
                        break;
                    }
                }
            });
        }
        drop(send);
        // Results are counted, and progress shown, here on the caller's thread.
        for (name, result) in receive {
            match result {
                Ok(Some(bytes)) => {
                    outcome.done += 1;
                    outcome.bytes += bytes;
                    progress(&name);
                }
                Ok(None) => outcome.already += 1,
                Err(e) => outcome.problems.push(format!("{name}: {e:#}")),
            }
        }
    });
    outcome.problems.sort();
    outcome
}
/// Store each file and free its local copy: the two steps of `push` and `evict` in one pass.
pub fn offload(store: &Store, entries: Vec<Entry>, progress: impl FnMut(&str)) -> Outcome {
    let here = entries
        .into_iter()
        .filter(|e| e.place() == Place::Here)
        .collect();
    each(
        here,
        |entry| {
            push_one(store, entry)?;
            evict_one(store, entry).map(Some)
        },
        progress,
    )
}
pub fn push(store: &Store, entries: Vec<Entry>, progress: impl FnMut(&str)) -> Outcome {
    let here = entries
        .into_iter()
        .filter(|e| e.place() == Place::Here)
        .collect();
    each(
        here,
        |entry| Ok(push_one(store, entry)?.then(|| entry.stored.as_ref().map_or(0, |s| s.1))),
        progress,
    )
}
pub fn fetch(store: &Store, entries: Vec<Entry>, progress: impl FnMut(&str)) -> Outcome {
    let wanted = entries
        .into_iter()
        .filter(|e| e.place() != Place::InPlace)
        .collect();
    each(
        wanted,
        |entry| {
            if entry.place() == Place::Here {
                return Ok(None);
            }
            let file = fetch_one(store, entry)?;
            Ok(Some(fs::metadata(file)?.len()))
        },
        progress,
    )
}
pub fn evict(store: &Store, entries: Vec<Entry>, progress: impl FnMut(&str)) -> Outcome {
    let here = entries
        .into_iter()
        .filter(|e| e.place() == Place::Here)
        .collect();
    each(here, |entry| evict_one(store, entry).map(Some), progress)
}

/// Called when a work is opened. Given a record, or a file in `files/`, whose file is in
/// storage and not on this machine, fetch it. Returns what to open: the file when there is
/// one, and otherwise the path as given.
pub fn ensure_local(path: &Path) -> Result<PathBuf> {
    // A list drawn before a file was evicted still names the file, not its record.
    let record = (crate::library::capture::is_folder(
        path.parent().and_then(Path::file_name),
        crate::library::capture::FILES,
    ) && !path.exists())
    .then(|| {
        let stem = path.file_stem()?;
        let mut name = stem.to_owned();
        name.push(".md");
        Some(
            crate::library::capture::folder(
                &path.parent()?.parent()?,
                crate::library::capture::SOURCES,
            )
            .join(name),
        )
    })
    .flatten();
    let Some(entry) = Entry::read(record.as_deref().unwrap_or(path)) else {
        return Ok(path.to_owned());
    };
    if record.is_some() && entry.file() != path {
        return Ok(path.to_owned());
    }
    if entry.place() != Place::Away {
        let file = entry.file();
        return Ok(if file.is_file() {
            file
        } else {
            path.to_owned()
        });
    }
    let root = entry
        .record
        .parent()
        .and_then(Path::parent)
        .context("No library folder")?;
    match Store::open(root)? {
        Some(store) => {
            FETCHED.store(0, Ordering::Relaxed);
            // One byte at least, so the opening page knows a fetch is under way.
            let size = entry.stored.as_ref().map_or(1, |stored| stored.1.max(1));
            EXPECTED.store(size, Ordering::Relaxed);
            let fetched = fetch_one(&store, &entry)
                .with_context(|| format!("Could not fetch {} from storage", entry.name));
            EXPECTED.store(0, Ordering::Relaxed);
            fetched
        }
        None => Ok(path.to_owned()),
    }
}

fn size(bytes: u64) -> String {
    match bytes {
        b if b >= 1 << 30 => format!("{:.1} GB", b as f64 / (1u64 << 30) as f64),
        b if b >= 1 << 20 => format!("{:.1} MB", b as f64 / (1u64 << 20) as f64),
        b => format!("{} KB", b.div_ceil(1024)),
    }
}

/// `leafdesk storage …` and `leafdesk files …`
pub fn run(command: &str, args: &[OsString], out: &mut dyn Write) -> Result<()> {
    let mut words: Vec<String> = Vec::new();
    let mut flags: Vec<(String, Option<String>)> = Vec::new();
    let mut root = None;
    let mut iter = args.iter().map(|a| a.to_string_lossy().into_owned());
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--library" => {
                root = Some(PathBuf::from(
                    iter.next().context("--library needs a folder")?,
                ))
            }
            "--all" | "--dry-run" | "--moved" => flags.push((arg, None)),
            "--endpoint" | "--bucket" | "--prefix" | "--region" | "--r2-account" | "--rclone" => {
                let value = iter
                    .next()
                    .with_context(|| format!("{arg} needs a value"))?;
                flags.push((arg, Some(value)));
            }
            flag if flag.starts_with("--") => bail!("Unknown flag {flag}. See leafdesk --help."),
            _ => words.push(arg),
        }
    }
    let flag = |name: &str| {
        flags
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone().unwrap_or_default())
    };
    let root = match root {
        Some(root) => root,
        None => crate::library::capture::vault_root()?,
    };
    let root = root.real_path().unwrap_or(root);
    let action = words.first().map(String::as_str);
    if command == "storage" {
        match action {
            None => match Config::load(&root)? {
                Some(config) if config.rclone.is_some() => {
                    writeln!(
                        out,
                        "Files are stored through rclone at {}.",
                        config.place()
                    )?;
                    match rclone_program() {
                        Ok(program) => writeln!(out, "rclone found at {}.", program.display())?,
                        Err(e) => writeln!(out, "{e}")?,
                    }
                }
                Some(config) => {
                    writeln!(
                        out,
                        "Files are stored in bucket {} at {} (folder “{}”).",
                        config.bucket, config.endpoint, config.prefix
                    )?;
                    match credentials(&config) {
                        Ok(_) => writeln!(out, "Keys found.")?,
                        Err(e) => writeln!(out, "{e}")?,
                    }
                }
                None => writeln!(
                    out,
                    "No storage set up for {}. See leafdesk storage set.",
                    root.display()
                )?,
            },
            Some("set") => {
                // Anything not given keeps its present value.
                let old = Config::load(&root)?;
                let config = if let Some(remote) = flag("--rclone") {
                    let remote = remote.trim_end_matches('/').to_owned();
                    check_remote(&remote)?;
                    rclone_program()?;
                    Config {
                        rclone: Some(remote),
                        endpoint: String::new(),
                        bucket: String::new(),
                        prefix: String::new(),
                        region: auto(),
                    }
                } else {
                    let old = old.clone().filter(|o| o.rclone.is_none());
                    let endpoint = match (flag("--endpoint"), flag("--r2-account"), &old) {
                        (Some(endpoint), _, _) => endpoint,
                        (None, Some(account), _) => {
                            format!("https://{account}.r2.cloudflarestorage.com")
                        }
                        (None, None, Some(old)) => old.endpoint.clone(),
                        _ => bail!(
                            "Give --rclone NAME:folder (Google Drive and others), --r2-account ID (Cloudflare R2) or --endpoint URL."
                        ),
                    };
                    let mut prefix = flag("--prefix")
                        .or_else(|| old.as_ref().map(|o| o.prefix.clone()))
                        .unwrap_or_else(|| "files/".into());
                    if !prefix.is_empty() && !prefix.ends_with('/') {
                        prefix.push('/');
                    }
                    let config = Config {
                        rclone: None,
                        endpoint: endpoint.trim_end_matches('/').to_owned(),
                        bucket: flag("--bucket")
                            .or_else(|| old.as_ref().map(|o| o.bucket.clone()))
                            .context("Give --bucket NAME.")?,
                        prefix: prefix.trim_start_matches('/').to_owned(),
                        region: flag("--region")
                            .or_else(|| old.as_ref().map(|o| o.region.clone()))
                            .unwrap_or_else(auto),
                    };
                    url::Url::parse(&config.endpoint)
                        .context("The endpoint is not a web address")?;
                    config
                };
                let stored = entries(&root)?
                    .iter()
                    .filter(|e| e.stored.is_some())
                    .count();
                let moved = old.as_ref().is_some_and(|o| o.place() != config.place());
                ensure!(
                    !moved || stored == 0 || flag("--moved").is_some(),
                    "{stored} files are stored at the present place and would not be found at a new one. Move them there first, then repeat this with --moved."
                );
                fs::create_dir_all(&root)?;
                config.save(&root)?;
                writeln!(out, "Saved {}.", root.join(CONFIG).display())?;
            }
            Some("login") => {
                let config = Config::load(&root)?.context("Run leafdesk storage set first.")?;
                ensure!(
                    config.rclone.is_none(),
                    "Nothing to do: rclone holds its own sign-in."
                );
                let (id, secret) = match (std::env::var(KEY_ID), std::env::var(SECRET)) {
                    (Ok(id), Ok(secret)) if !id.is_empty() && !secret.is_empty() => (id, secret),
                    _ => bail!(
                        "Run this with {KEY_ID} and {SECRET} set; they are then kept in the keychain."
                    ),
                };
                save_to_keychain(&config, &id, &secret)?;
                writeln!(
                    out,
                    "Keys saved in the keychain. The app can now fetch files on its own."
                )?;
            }
            _ => bail!("Use leafdesk storage, leafdesk storage set or leafdesk storage login."),
        }
        return Ok(());
    }
    let all = entries(&root)?;
    if action == Some("status") || action.is_none() {
        let (mut here, mut away, mut in_place, mut unstored) = ((0, 0u64), (0, 0u64), 0, (0, 0u64));
        for entry in &all {
            match (entry.place(), &entry.stored) {
                (Place::InPlace, _) => in_place += 1,
                (Place::Away, stored) => {
                    away.0 += 1;
                    away.1 += stored.as_ref().map_or(0, |s| s.1);
                }
                (Place::Here, stored) => {
                    let bytes = fs::metadata(entry.file()).map_or(0, |m| m.len());
                    here.0 += 1;
                    here.1 += bytes;
                    if stored.is_none() {
                        unstored.0 += 1;
                        unstored.1 += bytes;
                    }
                }
            }
        }
        writeln!(out, "{} files on this machine ({})", here.0, size(here.1))?;
        writeln!(
            out,
            "  of which {} not yet stored ({})",
            unstored.0,
            size(unstored.1)
        )?;
        writeln!(out, "{} files in storage only ({})", away.0, size(away.1))?;
        writeln!(out, "{in_place} books read in place, left where they are")?;
        if Config::load(&root)?.is_none() {
            writeln!(out, "No storage set up. See leafdesk storage set.")?;
        }
        return Ok(());
    }
    let chosen: Vec<Entry> =
        if flag("--all").is_some() || action == Some("push") && words.len() == 1 {
            all
        } else {
            ensure!(words.len() > 1, "Name the records, or use --all.");
            words[1..]
                .iter()
                .map(|word| {
                    let path = Path::new(word)
                        .real_path()
                        .with_context(|| format!("No such record: {word}"))?;
                    let found: Vec<Entry> = all
                        .iter()
                        .filter(|e| e.record == path || e.file() == path)
                        .cloned()
                        .collect();
                    ensure!(
                        !found.is_empty(),
                        "{word} is not a record with a file in this library"
                    );
                    Ok(found)
                })
                .collect::<Result<Vec<_>>>()?
                .into_iter()
                .flatten()
                .collect()
        };
    let store = Store::open(&root)?.context("No storage set up. See leafdesk storage set.")?;
    let (verb, outcome) = match action {
        Some("push") if flag("--dry-run").is_some() => {
            let waiting: Vec<&Entry> = chosen
                .iter()
                .filter(|e| e.place() == Place::Here && e.stored.is_none())
                .collect();
            let bytes: u64 = waiting
                .iter()
                .map(|e| fs::metadata(e.file()).map_or(0, |m| m.len()))
                .sum();
            writeln!(
                out,
                "{} files ({}) would be stored.",
                waiting.len(),
                size(bytes)
            )?;
            return Ok(());
        }
        Some("push") => (
            "stored",
            push(&store, chosen, |name| eprintln!("stored {name}")),
        ),
        Some("fetch") => (
            "fetched",
            fetch(&store, chosen, |name| eprintln!("fetched {name}")),
        ),
        Some("evict") => ("removed from this machine", evict(&store, chosen, |_| {})),
        _ => bail!("Use leafdesk files status, push, fetch or evict."),
    };
    writeln!(
        out,
        "{} files {verb} ({}); {} already in place.",
        outcome.done,
        size(outcome.bytes),
        outcome.already
    )?;
    for problem in &outcome.problems {
        writeln!(out, "Problem: {problem}")?;
    }
    ensure!(
        outcome.problems.is_empty(),
        "{} files had problems",
        outcome.problems.len()
    );
    Ok(())
}

#[cfg(target_os = "macos")]
fn save_to_keychain(config: &Config, id: &str, secret: &str) -> Result<()> {
    use std::process::{Command, Stdio};
    ensure!(
        !id.contains(['"', '\\', '\n', ':'])
            && !secret.contains(['"', '\\', '\n'])
            && !config.keychain_account().contains(['"', '\\', '\n', '\r']),
        "These keys contain characters the keychain command cannot take"
    );
    // Through standard input, so the secret never appears in the list of running commands.
    let mut child = Command::new("/usr/bin/security")
        .arg("-i")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()?;
    writeln!(
        child.stdin.take().context("No keychain input")?,
        "add-generic-password -U -s \"Leafdesk storage\" -a \"{}\" -w \"{id}:{secret}\"",
        config.keychain_account()
    )?;
    ensure!(child.wait()?.success(), "The keychain refused the keys");
    Ok(())
}
#[cfg(not(target_os = "macos"))]
fn save_to_keychain(_: &Config, _: &str, _: &str) -> Result<()> {
    bail!("Saving keys is only available on the Mac for now; set the two environment variables.")
}
