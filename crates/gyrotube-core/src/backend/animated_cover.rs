use super::lyrics::{normalize_lyrics_match, strip_lyrics_query_noise};
use super::*;

const BETTER_LYRICS_ARTWORK_URL: &str = "https://lyrics-api.boidu.dev/artwork";
const ARTWORK_API_BASE: &str = "https://artwork.m8tec.top/api/v1/artwork";
const ANIMATED_COVER_CACHE_MAX: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AnimatedCoverUrls {
    pub square_url: Option<String>,
    pub tall_url: Option<String>,
}

#[derive(serde::Deserialize)]
struct ArtworkApiResponse {
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    url_tall: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct BetterLyricsArtworkResponse {
    #[serde(default)]
    animated: Option<String>,
    #[serde(default)]
    animated_vertical: Option<String>,
    #[serde(default)]
    video_url: Option<String>,
    #[serde(default)]
    video_url_vertical: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct ItunesSearchResponse {
    #[serde(default)]
    results: Vec<ItunesSongResult>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct ItunesSongResult {
    #[serde(default)]
    track_name: Option<String>,
    #[serde(default)]
    artist_name: Option<String>,
    #[serde(default)]
    collection_view_url: Option<String>,
}

impl Backend {
    /// Resolves Apple Music animated album artwork HLS playlist URLs (`.m3u8`)
    /// — both square (`1:1`) and tall (`3:4`) variants when available — via
    /// `artwork.m8tec.top` (direct album search, or iTunes song lookup fallback).
    pub async fn fetch_animated_cover(
        &self,
        title: &str,
        artist: &str,
        album: Option<&str>,
    ) -> Option<AnimatedCoverUrls> {
        let artist_q = primary_artist(artist);
        let clean_title = strip_lyrics_query_noise(title);
        if artist_q.is_empty() && clean_title.is_empty() {
            return None;
        }

        let album_clean = album
            .map(str::trim)
            .filter(|a| !a.is_empty())
            .map(strip_lyrics_query_noise)
            .filter(|a| !a.is_empty());

        let cache_key = if let Some(ref alb) = album_clean {
            format!(
                "album:{}:{}",
                normalize_lyrics_match(artist_q),
                normalize_lyrics_match(alb)
            )
        } else {
            format!(
                "track:{}:{}",
                normalize_lyrics_match(artist_q),
                normalize_lyrics_match(&clean_title)
            )
        };

        if let Ok(cache) = self.animated_cover_cache.read()
            && let Some(cached) = cache.get(&cache_key)
        {
            return cached.clone();
        }

        let mut resolved: Option<AnimatedCoverUrls> = None;

        // 1. Primary: Better Lyrics /artwork (supports direct MP4 streams + HLS)
        if !clean_title.is_empty() {
            resolved = self
                .query_better_lyrics_artwork(&clean_title, artist_q)
                .await;
        }

        // 2. Fallback: direct artist + album lookup on artwork.m8tec.top
        if resolved.is_none()
            && let Some(ref alb) = album_clean
            && !artist_q.is_empty()
        {
            resolved = self.query_m8tec_search(artist_q, alb).await;
        }

        // 3. Fallback: find Apple Music album URL via iTunes Search API, then query /artwork/url
        if resolved.is_none()
            && !clean_title.is_empty()
            && let Some(album_url) = self.resolve_itunes_album_url(artist_q, &clean_title).await
        {
            resolved = self.query_m8tec_by_url(&album_url).await;
        }

        if let Ok(mut cache) = self.animated_cover_cache.write() {
            if cache.len() >= ANIMATED_COVER_CACHE_MAX {
                cache.clear();
            }
            cache.insert(cache_key, resolved.clone());
        }

        resolved
    }

    async fn query_m8tec_search(&self, artist: &str, album: &str) -> Option<AnimatedCoverUrls> {
        let resp = self
            .http
            .get(format!("{ARTWORK_API_BASE}/search"))
            .query(&[("artist", artist), ("album", album)])
            .header(reqwest::header::USER_AGENT, "GyroTube/1.0")
            .send()
            .await
            .ok()?;

        if !resp.status().is_success() {
            return None;
        }

        let body: ArtworkApiResponse = resp.json().await.ok()?;
        parse_artwork_urls(body)
    }

    async fn query_better_lyrics_artwork(
        &self,
        title: &str,
        artist: &str,
    ) -> Option<AnimatedCoverUrls> {
        let mut params = vec![("s", title)];
        if !artist.is_empty() {
            params.push(("a", artist));
        }
        let resp = self
            .http
            .get(BETTER_LYRICS_ARTWORK_URL)
            .query(&params)
            .header(reqwest::header::USER_AGENT, "GyroTube/1.0")
            .timeout(std::time::Duration::from_secs(3))
            .send()
            .await
            .ok()?;

        if !resp.status().is_success() {
            return None;
        }

        let body: BetterLyricsArtworkResponse = resp.json().await.ok()?;
        parse_better_lyrics_artwork(body)
    }

    async fn query_m8tec_by_url(&self, apple_music_url: &str) -> Option<AnimatedCoverUrls> {
        let resp = self
            .http
            .get(format!("{ARTWORK_API_BASE}/url"))
            .query(&[("url", apple_music_url)])
            .header(reqwest::header::USER_AGENT, "GyroTube/1.0")
            .send()
            .await
            .ok()?;

        if !resp.status().is_success() {
            return None;
        }

        let body: ArtworkApiResponse = resp.json().await.ok()?;
        parse_artwork_urls(body)
    }

    async fn resolve_itunes_album_url(&self, artist: &str, title: &str) -> Option<String> {
        let term = if artist.is_empty() {
            title.to_string()
        } else {
            format!("{artist} {title}")
        };
        let resp = self
            .http
            .get("https://itunes.apple.com/search")
            .query(&[
                ("term", term.as_str()),
                ("media", "music"),
                ("entity", "song"),
                ("limit", "5"),
            ])
            .header(reqwest::header::USER_AGENT, "GyroTube/1.0")
            .send()
            .await
            .ok()?;

        if !resp.status().is_success() {
            return None;
        }

        let body: ItunesSearchResponse = resp.json().await.ok()?;
        pick_itunes_album_url(&body.results, artist, title)
    }
}

fn primary_artist(artist: &str) -> &str {
    artist
        .split([',', '•', '·', '&'])
        .next()
        .unwrap_or(artist)
        .trim()
}

fn sanitize_media_url(raw: Option<String>) -> Option<String> {
    raw.map(|u| u.trim().to_string()).filter(|u| {
        if !u.starts_with("https://") {
            return false;
        }
        let path = u.split('?').next().unwrap_or(u).to_ascii_lowercase();
        path.ends_with(".mp4")
            || path.ends_with(".m3u8")
            || path.contains(".mp4")
            || path.contains(".m3u8")
    })
}

fn parse_artwork_urls(resp: ArtworkApiResponse) -> Option<AnimatedCoverUrls> {
    let square_url = sanitize_media_url(resp.url);
    let tall_url = sanitize_media_url(resp.url_tall);
    if square_url.is_none() && tall_url.is_none() {
        return None;
    }
    Some(AnimatedCoverUrls {
        square_url,
        tall_url,
    })
}

fn parse_better_lyrics_artwork(resp: BetterLyricsArtworkResponse) -> Option<AnimatedCoverUrls> {
    let square_url =
        sanitize_media_url(resp.video_url).or_else(|| sanitize_media_url(resp.animated));
    let tall_url = sanitize_media_url(resp.video_url_vertical)
        .or_else(|| sanitize_media_url(resp.animated_vertical));
    if square_url.is_none() && tall_url.is_none() {
        return None;
    }
    Some(AnimatedCoverUrls {
        square_url,
        tall_url,
    })
}

fn strip_url_query(url: &str) -> String {
    url.split('?').next().unwrap_or(url).trim().to_string()
}

fn pick_itunes_album_url(
    results: &[ItunesSongResult],
    artist: &str,
    title: &str,
) -> Option<String> {
    let want_artist = normalize_lyrics_match(artist);
    let want_title = normalize_lyrics_match(title);

    // Prefer exact/contains match on both artist and title
    for item in results {
        let Some(ref raw_url) = item.collection_view_url else {
            continue;
        };
        let got_artist = item
            .artist_name
            .as_deref()
            .map(normalize_lyrics_match)
            .unwrap_or_default();
        let got_title = item
            .track_name
            .as_deref()
            .map(normalize_lyrics_match)
            .unwrap_or_default();

        let artist_ok = want_artist.is_empty()
            || got_artist == want_artist
            || got_artist.contains(&want_artist)
            || want_artist.contains(&got_artist);
        let title_ok = want_title.is_empty()
            || got_title == want_title
            || got_title.contains(&want_title)
            || want_title.contains(&got_title);

        if artist_ok && title_ok {
            let clean = strip_url_query(raw_url);
            if clean.starts_with("https://music.apple.com/") {
                return Some(clean);
            }
        }
    }

    // Fallback: first result with matching artist and valid Apple Music album URL
    for item in results {
        let Some(ref raw_url) = item.collection_view_url else {
            continue;
        };
        let got_artist = item
            .artist_name
            .as_deref()
            .map(normalize_lyrics_match)
            .unwrap_or_default();
        if want_artist.is_empty()
            || got_artist.contains(&want_artist)
            || want_artist.contains(&got_artist)
        {
            let clean = strip_url_query(raw_url);
            if clean.starts_with("https://music.apple.com/") {
                return Some(clean);
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_both_square_and_tall_m3u8() {
        let resp: ArtworkApiResponse = serde_json::from_str(
            r#"{
                "url": "https://mvod.itunes.apple.com/a/square.m3u8",
                "url_tall": "https://mvod.itunes.apple.com/a/tall.m3u8"
            }"#,
        )
        .unwrap();
        assert_eq!(
            parse_artwork_urls(resp),
            Some(AnimatedCoverUrls {
                square_url: Some("https://mvod.itunes.apple.com/a/square.m3u8".into()),
                tall_url: Some("https://mvod.itunes.apple.com/a/tall.m3u8".into()),
            })
        );
    }

    #[test]
    fn parses_tall_only_when_square_missing() {
        let resp: ArtworkApiResponse = serde_json::from_str(
            r#"{
                "url": null,
                "url_tall": "https://mvod.itunes.apple.com/a/tall.m3u8"
            }"#,
        )
        .unwrap();
        assert_eq!(
            parse_artwork_urls(resp),
            Some(AnimatedCoverUrls {
                square_url: None,
                tall_url: Some("https://mvod.itunes.apple.com/a/tall.m3u8".into()),
            })
        );
    }

    #[test]
    fn returns_none_when_both_missing() {
        let resp: ArtworkApiResponse = serde_json::from_str(r#"{"url": null}"#).unwrap();
        assert_eq!(parse_artwork_urls(resp), None);
    }

    #[test]
    fn better_lyrics_artwork_prefers_mp4_over_hls_and_falls_back() {
        let resp: BetterLyricsArtworkResponse = serde_json::from_str(
            r#"{
                "animated": "https://mvod.itunes.apple.com/a/square.m3u8",
                "animatedVertical": "https://mvod.itunes.apple.com/a/tall.m3u8",
                "videoUrl": "https://mvod.itunes.apple.com/a/square.mp4",
                "videoUrlVertical": null
            }"#,
        )
        .unwrap();
        assert_eq!(
            parse_better_lyrics_artwork(resp),
            Some(AnimatedCoverUrls {
                square_url: Some("https://mvod.itunes.apple.com/a/square.mp4".into()),
                tall_url: Some("https://mvod.itunes.apple.com/a/tall.m3u8".into()),
            })
        );
    }

    #[test]
    fn better_lyrics_artwork_rejects_non_https_urls() {
        let resp: BetterLyricsArtworkResponse = serde_json::from_str(
            r#"{
                "animated": "http://insecure.example.com/square.m3u8",
                "videoUrl": "javascript:alert(1)"
            }"#,
        )
        .unwrap();
        assert_eq!(parse_better_lyrics_artwork(resp), None);
    }

    #[test]
    fn strips_track_query_from_itunes_album_url() {
        let results = vec![ItunesSongResult {
            track_name: Some("Blinding Lights".into()),
            artist_name: Some("The Weeknd".into()),
            collection_view_url: Some(
                "https://music.apple.com/us/album/after-hours/1499378108?i=1499378607&uo=4".into(),
            ),
        }];
        let picked = pick_itunes_album_url(&results, "The Weeknd", "Blinding Lights");
        assert_eq!(
            picked.as_deref(),
            Some("https://music.apple.com/us/album/after-hours/1499378108")
        );
    }
}
