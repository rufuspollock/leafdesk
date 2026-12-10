//! Cover images live in the local cache. Only managed captures can trigger a network lookup.
use super::{capture, identifiers};
use anyhow::{Result, ensure};
use image::ImageReader;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Cursor, Read},
    path::{Path, PathBuf},
    time::Duration,
};

struct Cover {
    path: PathBuf,
    remote_isbn: Option<String>,
}

fn thumbnail(data: &[u8], dest: &Path) -> Result<()> {
    let reader = || -> Result<_> { Ok(ImageReader::new(Cursor::new(data)).with_guessed_format()?) };
    let (w, h) = reader()?.into_dimensions()?;
    ensure!(
        w > 0 && h > 0 && u64::from(w) * u64::from(h) <= 24_000_000,
        "Oversized cover"
    );
    let small = reader()?.decode()?.thumbnail(120, 176);
    let dir = dest.parent().unwrap();
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    small.write_to(&mut tmp, image::ImageFormat::Png)?;
    tmp.persist(dest)?;
    Ok(())
}

fn inspect(record: &Path, file: &Path, dir: &Path) -> Option<Cover> {
    let mut isbn = None;
    if file
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("epub"))
        && let Ok((embedded, ids)) = crate::book::cover_metadata(file)
    {
        if let Some(data) = embedded {
            let path = dir.join(format!("{:x}.png", Sha256::digest(&data)));
            if path.exists() || thumbnail(&data, &path).is_ok() {
                return Some(Cover {
                    path,
                    remote_isbn: None,
                });
            }
        }
        isbn = ids.into_iter().find_map(|s| {
            let s = s.trim();
            identifiers::isbn(s.strip_prefix("urn:isbn:").unwrap_or(s))
        });
    }
    let id = isbn.or_else(|| capture::record_isbn(record))?;
    Some(Cover {
        path: dir.join(format!("isbn-{id}.png")),
        remote_isbn: Some(id),
    })
}

pub(super) fn indexed(record: &Path, file: &Path) -> Option<PathBuf> {
    inspect(record, file, &crate::data_dir().join("covers")).map(|c| c.path)
}

pub fn set_enabled(enabled: bool) -> Result<()> {
    let dir = crate::data_dir();
    fs::create_dir_all(&dir)?;
    let flag = dir.join("disable-online-covers");
    if enabled {
        match fs::remove_file(flag) {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
    } else {
        fs::write(flag, b"")?;
    }
    Ok(())
}

pub fn cache_capture(saved: &capture::Capture) -> Result<()> {
    if crate::data_dir().join("disable-online-covers").is_file() {
        return Ok(());
    }
    let dir = crate::data_dir().join("covers");
    let Some(cover) = inspect(
        &saved.record,
        saved.attachment.as_deref().unwrap_or(&saved.record),
        &dir,
    ) else {
        return Ok(());
    };
    let Some(id) = cover.remote_isbn else {
        return Ok(());
    };
    let miss = cover.path.with_extension("missing");
    if cover.path.is_file() || miss.is_file() {
        return Ok(());
    }
    fs::create_dir_all(dir)?;
    let url = format!("https://covers.openlibrary.org/b/isbn/{id}-M.jpg?default=false");
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(4)))
        .build()
        .new_agent();
    match agent.get(&url).header("User-Agent", "Leafdesk/0.1").call() {
        Ok(mut response) => {
            let mut data = Vec::new();
            response
                .body_mut()
                .as_reader()
                .take(2 * 1024 * 1024 + 1)
                .read_to_end(&mut data)?;
            ensure!(data.len() <= 2 * 1024 * 1024, "Cover is too large");
            thumbnail(&data, &cover.path)?;
        }
        Err(ureq::Error::StatusCode(404)) => fs::write(miss, b"")?,
        Err(e) => return Err(e.into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    fn fixture(path: &Path, manifest: &str, metadata: &str) {
        let zipfile = fs::File::create(path).unwrap();
        let mut zip = zip::ZipWriter::new(zipfile);
        let opf = format!(
            "<package><metadata><identifier>urn:isbn:9780140328721</identifier>{metadata}</metadata><manifest>{manifest}</manifest></package>"
        );
        let mut cover = Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(200, 300)
            .write_to(&mut cover, image::ImageFormat::Png)
            .unwrap();
        for (name, data) in [
            (
                "META-INF/container.xml",
                &b"<container><rootfile full-path='Book/package.opf'/></container>"[..],
            ),
            ("Book/package.opf", opf.as_bytes()),
            ("Book/plates/Cover art.png", cover.get_ref().as_slice()),
        ] {
            zip.start_file(name, SimpleFileOptions::default()).unwrap();
            zip.write_all(data).unwrap();
        }
        zip.finish().unwrap();
    }
    #[test]
    fn embedded_epub2_and_epub3_covers_beat_isbn_and_share_cached_thumbnail() {
        let tmp = tempfile::tempdir().unwrap();
        let cache = tmp.path().join("covers");
        let p = tmp.path().join("book.epub");
        let mut thumbnails = vec![];
        for (item, meta) in [
            (
                "<item id='jacket' href='plates/Cover%20art.png' properties='cover-image'/>",
                "",
            ),
            (
                "<item id='jacket' href='plates/Cover%20art.png'/>",
                "<meta name='cover' content='jacket'/>",
            ),
        ] {
            fixture(&p, item, meta);
            let cover = inspect(&p, &p, &cache).unwrap();
            assert!(cover.remote_isbn.is_none());
            assert!(cover.path.is_file());
            let (w, h) = image::image_dimensions(&cover.path).unwrap();
            assert!(w <= 120 && h <= 176);
            thumbnails.push(cover.path);
        }
        assert_eq!(thumbnails[0], thumbnails[1]);
        fixture(&p, "", "");
        let cover = inspect(&p, &p, &cache).unwrap();
        assert_eq!(cover.remote_isbn.as_deref(), Some("9780140328721"));
        assert!(!cover.path.exists());
        fs::write(&p, "malformed").unwrap();
        assert!(inspect(&p, &p, &cache).is_none());
    }
}
