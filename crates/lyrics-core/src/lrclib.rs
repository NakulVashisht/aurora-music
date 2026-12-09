use serde::Deserialize;

/// LRCLIB (https://lrclib.net) client. Returns raw synced-LRC text.
pub struct Lrclib {
    http: reqwest::Client,
}

#[derive(Deserialize)]
struct Hit {
    #[serde(rename = "syncedLyrics")]
    synced: Option<String>,
}

impl Lrclib {
    pub fn new() -> Self {
        Self {
            http: reqwest::Client::builder()
                .user_agent("AuroraMusic/0.1 (+https://github.com/NakulVashisht/aurora-music)")
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .expect("reqwest client"),
        }
    }

    /// Exact match by artist/title/duration, falling back to a text search.
    pub async fn fetch(
        &self,
        artist: &str,
        title: &str,
        duration_secs: u64,
    ) -> anyhow::Result<Option<String>> {
        let exact = self
            .http
            .get("https://lrclib.net/api/get")
            .query(&[
                ("artist_name", artist),
                ("track_name", title),
                ("duration", &duration_secs.to_string()),
            ])
            .send()
            .await?;
        if exact.status().is_success() {
            if let Some(l) = exact.json::<Hit>().await?.synced {
                return Ok(Some(l));
            }
        }

        let found = self
            .http
            .get("https://lrclib.net/api/search")
            .query(&[("q", &format!("{artist} {title}"))])
            .send()
            .await?;
        if !found.status().is_success() {
            return Ok(None);
        }
        let hits: Vec<Hit> = found.json().await?;
        Ok(hits.into_iter().find_map(|h| h.synced))
    }
}

impl Default for Lrclib {
    fn default() -> Self {
        Self::new()
    }
}
