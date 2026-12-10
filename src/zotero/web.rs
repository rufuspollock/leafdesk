//! Fetch a file straight from Zotero's servers, for the ones Zotero keeps online and has not
//! downloaded to this machine. Needs an API key the reader creates in their Zotero account.
use super::*;
use md5::Md5;
use std::time::Duration;

pub(crate) const KEY: &str = "ZOTERO_API_KEY";

#[derive(Clone)]
pub struct Web {
    pub api: String,
    pub key: String,
}
impl std::fmt::Debug for Web {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Web({})", self.api)
    }
}
impl Web {
    pub fn from_env(api: Option<String>) -> Result<Self> {
        let key = std::env::var(KEY).ok().filter(|k| !k.trim().is_empty()).with_context(|| {
            format!("Fetching from Zotero needs an API key in {KEY}. Create a read-only one at https://www.zotero.org/settings/keys (tick the group libraries too).")
        })?;
        Ok(Self {
            api: api.unwrap_or_else(|| "https://api.zotero.org".into()),
            key: key.trim().to_owned(),
        })
    }

    /// Download `remote` (such as `users/1/items/ABCD2345`) to `target`.
    pub(super) fn file(&self, remote: &str, target: &Path, md5: Option<&str>) -> Result<()> {
        let config = || {
            ureq::Agent::config_builder()
                .timeout_connect(Some(Duration::from_secs(20)))
                .timeout_recv_response(Some(Duration::from_secs(60)))
                .timeout_recv_body(Some(Duration::from_secs(1800)))
                .http_status_as_error(false)
        };
        // Zotero answers with a short-lived address at its file host. Follow it by hand so the
        // API key is sent to Zotero only.
        let asking = config()
            .max_redirects(0)
            .max_redirects_will_error(false)
            .build()
            .new_agent();
        let url = format!("{}/{remote}/file", self.api.trim_end_matches('/'));
        let mut response = None;
        for attempt in 0..4 {
            let answer = asking
                .get(&url)
                .header("Zotero-API-Key", &self.key)
                .header("Zotero-API-Version", "3")
                .call()
                .context("Could not reach Zotero")?;
            let wait = answer
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok()?.parse::<u64>().ok());
            match (answer.status().as_u16(), wait) {
                (429 | 503, Some(seconds)) if attempt < 3 => {
                    std::thread::sleep(Duration::from_secs(seconds.min(60)))
                }
                _ => {
                    response = Some(answer);
                    break;
                }
            }
        }
        let mut response = response.context("Zotero is busy; try again later")?;
        let code = response.status().as_u16();
        if (300..400).contains(&code) {
            let next = response
                .headers()
                .get("location")
                .and_then(|v| v.to_str().ok())
                .context("Zotero gave no address for the file")?
                .to_owned();
            response = config()
                .build()
                .new_agent()
                .get(&next)
                .call()
                .context("Could not reach Zotero's file store")?;
        }
        match response.status().as_u16() {
            200 => {}
            403 => bail!("the API key may not read this library"),
            404 => bail!("Zotero's servers do not have this file"),
            code => bail!("Zotero answered {code}"),
        }
        crate::storage::download(response.body_mut().as_reader(), target, None)?;
        if let Some(expected) = md5 {
            let mut digest = Md5::new();
            std::io::copy(&mut File::open(target)?, &mut digest)?;
            let got: String = digest
                .finalize()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            if !got.eq_ignore_ascii_case(expected) {
                fs::remove_file(target)?;
                bail!("the file arrived damaged");
            }
        }
        Ok(())
    }
}
