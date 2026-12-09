use super::*;
use super::lyrics_word::ensure_word_timings;
use super::parsers::*;
use super::romanize::enrich_romanization;
use crate::models::{LyricsSourceOption, LyricsSyncKind};

impl Backend {
    pub async fn fetch_synced_lyrics(&self, track: &Track) -> Result<LyricsData, String> {
        let key = self.lyrics_cache_key(track);
        if let Some(cached) = self.cached_lyrics(&key).and_then(|entry| entry.best) {
            return Ok(cached);
        }
        let result = self.fetch_synced_lyrics_uncached(track).await;
        if let Ok(data) = &result {
            let data = data.clone();
            self.store_lyrics(key, move |entry| entry.best = Some(data));
        }
        result
    }

    async fn fetch_synced_lyrics_uncached(&self, track: &Track) -> Result<LyricsData, String> {
        let mut offline_fallback: Option<LyricsData> = None;
        if !track.id.is_empty()
            && validate_video_id(&track.id).is_ok()
            && let Some(dl_dir) = crate::models::downloads_dir()
        {
            let lyrics_path = dl_dir.join(format!("{}.lyrics.json", track.id));
            if let Ok(bytes) = tokio::fs::read(&lyrics_path).await
                && let Ok(mut saved) = serde_json::from_slice::<LyricsData>(&bytes)
            {
                if let LyricsData::Synced(ref mut lines) = saved {
                    enrich_romanization(lines);
                    if lines.iter().any(|l| !l.words.is_empty()) {
                        return Ok(saved);
                    }
                }
                offline_fallback = Some(saved);
            }
        }

        let artist_q = track
            .artist
            .split([',', '•', '·', '&'])
            .next()
            .unwrap_or(&track.artist)
            .trim();
        let clean_title = strip_lyrics_query_noise(&track.title);

        if let Some(mut word_lines) = self
            .fetch_word_synced_lyrics(track, artist_q, &clean_title)
            .await
        {
            ensure_word_timings(&mut word_lines);
            enrich_romanization(&mut word_lines);
            return Ok(LyricsData::Synced(word_lines));
        }

        if let Some(mut saved) = offline_fallback {
            if let LyricsData::Synced(ref mut lines) = saved {
                ensure_word_timings(lines);
            }
            return Ok(saved);
        }

        let mut ytm_plain: Option<String> = None;
        if !track.id.is_empty()
            && validate_video_id(&track.id).is_ok()
            && let Ok(details) = self.innertube.fetch_music_details(&track.id).await
            && let Some(lyrics_id) = details.lyrics_browse_id
            && let Ok(data) = self.innertube.fetch_lyrics_data(&lyrics_id).await
        {
            match data {
                LyricsData::Synced(mut lines) if !lines.is_empty() => {
                    ensure_word_timings(&mut lines);
                    enrich_romanization(&mut lines);
                    return Ok(LyricsData::Synced(lines));
                }
                LyricsData::Plain(text) if !text.trim().is_empty() => {
                    ytm_plain = Some(text);
                }
                _ => {}
            }
        }

        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct LrcLibResp {
            #[serde(default)]
            track_name: Option<String>,
            #[serde(default)]
            artist_name: Option<String>,
            #[serde(default)]
            duration: Option<f64>,
            synced_lyrics: Option<String>,
            plain_lyrics: Option<String>,
        }

        let mut params = vec![
            ("artist_name", artist_q.to_string()),
            ("track_name", track.title.clone()),
        ];
        if let Some(ref album) = track.album {
            params.push(("album_name", album.clone()));
        }
        if let Some(dur) = track.duration_secs {
            params.push(("duration", dur.to_string()));
        }

        let mut lrclib_exact_plain: Option<String> = None;
        if let Ok(resp) = self
            .http
            .get("https://lrclib.net/api/get")
            .query(&params)
            .header(reqwest::header::USER_AGENT, "GyroTube/1.0")
            .send()
            .await
            && resp.status().is_success()
            && let Ok(body) = resp.json::<LrcLibResp>().await
        {
            if let Some(synced) = body.synced_lyrics.filter(|s| !s.trim().is_empty()) {
                let mut lines = parse_lrc(&synced);
                if !lines.is_empty() {
                    ensure_word_timings(&mut lines);
                    enrich_romanization(&mut lines);
                    return Ok(LyricsData::Synced(lines));
                }
            }
            if let Some(plain) = body.plain_lyrics.filter(|s| !s.trim().is_empty()) {
                lrclib_exact_plain = Some(plain);
            }
        }

        let mut lrclib_search_plain: Option<String> = None;
        let search_query = format!("{artist_q} {clean_title}");
        if let Ok(resp) = self
            .http
            .get("https://lrclib.net/api/search")
            .query(&[("q", search_query.trim())])
            .header(reqwest::header::USER_AGENT, "GyroTube/1.0")
            .send()
            .await
            && resp.status().is_success()
            && let Ok(list) = resp.json::<Vec<LrcLibResp>>().await
        {
            let expected_title = normalize_lyrics_match(&clean_title);
            let expected_artist = normalize_lyrics_match(artist_q);
            let mut best_synced: Option<(f64, Vec<crate::models::SyncedLyricLine>)> = None;

            for item in list {
                let item_title = normalize_lyrics_match(item.track_name.as_deref().unwrap_or(""));
                let item_artist = normalize_lyrics_match(item.artist_name.as_deref().unwrap_or(""));
                let title_ok = expected_title.is_empty()
                    || item_title == expected_title
                    || item_title.contains(&expected_title)
                    || expected_title.contains(&item_title);
                let artist_ok = expected_artist.is_empty()
                    || item_artist.contains(&expected_artist)
                    || expected_artist.contains(&item_artist);
                if !title_ok || !artist_ok {
                    continue;
                }
                let dur_diff = match (track.duration_secs, item.duration) {
                    (Some(exp), Some(got)) if exp > 0 && got > 0.0 => (exp as f64 - got).abs(),
                    _ => 0.0,
                };
                if dur_diff > 8.0 {
                    continue;
                }
                if let Some(synced) = item.synced_lyrics.filter(|s| !s.trim().is_empty()) {
                    let lines = parse_lrc(&synced);
                    if !lines.is_empty()
                        && best_synced
                            .as_ref()
                            .is_none_or(|(best_diff, _)| dur_diff < *best_diff)
                    {
                        best_synced = Some((dur_diff, lines));
                    }
                } else if lrclib_search_plain.is_none()
                    && let Some(plain) = item.plain_lyrics.filter(|s| !s.trim().is_empty())
                {
                    lrclib_search_plain = Some(plain);
                }
            }
            if let Some((_, mut lines)) = best_synced {
                ensure_word_timings(&mut lines);
                enrich_romanization(&mut lines);
                return Ok(LyricsData::Synced(lines));
            }
        }

        if let Some(plain) = ytm_plain {
            return Ok(LyricsData::Plain(plain));
        }

        if let Some(plain) = lrclib_exact_plain {
            return Ok(LyricsData::Plain(plain));
        }

        if let Ok(plain) = self.fetch_lyrics(&track.id).await {
            return Ok(LyricsData::Plain(plain));
        }

        if let Some(plain) = lrclib_search_plain {
            return Ok(LyricsData::Plain(plain));
        }

        Err(String::from("No hay letras disponibles para esta pista."))
    }

    pub async fn fetch_lyrics_sources(&self, track: &Track) -> Result<Vec<LyricsSourceOption>, String> {
        let key = self.lyrics_cache_key(track);
        if let Some(cached) = self.cached_lyrics(&key).and_then(|entry| entry.sources) {
            return Ok(cached);
        }
        let sources = self.fetch_lyrics_sources_uncached(track).await?;
        let best = best_from_sources(&sources);
        let cached_sources = sources.clone();
        self.store_lyrics(key, move |entry| {
            if entry.best.is_none() {
                entry.best = best;
            }
            entry.sources = Some(cached_sources);
        });
        Ok(sources)
    }

    async fn fetch_lyrics_sources_uncached(
        &self,
        track: &Track,
    ) -> Result<Vec<LyricsSourceOption>, String> {
        let artist_q = track
            .artist
            .split([',', '•', '·', '&'])
            .next()
            .unwrap_or(&track.artist)
            .trim()
            .to_string();
        let clean_title = strip_lyrics_query_noise(&track.title);

        let bl_fut = self.fetch_better_lyrics_ttml_any(track, &artist_q, &clean_title);
        let lp_fut = self.fetch_lyricsplus_from_url(
            super::lyrics_word::LYRICSPLUS_URL,
            track,
            &artist_q,
            &clean_title,
            true,
        );

        let ytm_fut = async {
            if !track.id.is_empty()
                && validate_video_id(&track.id).is_ok()
                && let Ok(details) = self.innertube.fetch_music_details(&track.id).await
                && let Some(lyrics_id) = details.lyrics_browse_id
                && let Ok(data) = self.innertube.fetch_lyrics_data(&lyrics_id).await
            {
                return Some(data);
            }
            None
        };

        let lrclib_fut = async {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct LrcResp {
                #[serde(default)]
                track_name: Option<String>,
                #[serde(default)]
                artist_name: Option<String>,
                #[serde(default)]
                duration: Option<f64>,
                synced_lyrics: Option<String>,
                plain_lyrics: Option<String>,
            }
            let mut synced_out: Option<String> = None;
            let mut plain_out: Option<String> = None;

            let mut params = vec![
                ("artist_name", artist_q.clone()),
                ("track_name", track.title.clone()),
            ];
            if let Some(ref album) = track.album {
                params.push(("album_name", album.clone()));
            }
            if let Some(dur) = track.duration_secs {
                params.push(("duration", dur.to_string()));
            }
            if let Ok(resp) = self
                .http
                .get("https://lrclib.net/api/get")
                .query(&params)
                .header(reqwest::header::USER_AGENT, "GyroTube/1.0")
                .send()
                .await
                && resp.status().is_success()
                && let Ok(body) = resp.json::<LrcResp>().await
            {
                synced_out = body.synced_lyrics.filter(|s| !s.trim().is_empty());
                plain_out = body.plain_lyrics.filter(|s| !s.trim().is_empty());
            }

            if synced_out.is_none() {
                let search_query = format!("{artist_q} {clean_title}");
                if let Ok(resp) = self
                    .http
                    .get("https://lrclib.net/api/search")
                    .query(&[("q", search_query.trim())])
                    .header(reqwest::header::USER_AGENT, "GyroTube/1.0")
                    .send()
                    .await
                    && resp.status().is_success()
                    && let Ok(list) = resp.json::<Vec<LrcResp>>().await
                {
                    let expected_title = normalize_lyrics_match(&clean_title);
                    let expected_artist = normalize_lyrics_match(&artist_q);
                    let mut best_synced: Option<(f64, String)> = None;

                    for item in list {
                        let item_title =
                            normalize_lyrics_match(item.track_name.as_deref().unwrap_or(""));
                        let item_artist =
                            normalize_lyrics_match(item.artist_name.as_deref().unwrap_or(""));
                        let title_ok = expected_title.is_empty()
                            || item_title == expected_title
                            || item_title.contains(&expected_title)
                            || expected_title.contains(&item_title);
                        let artist_ok = expected_artist.is_empty()
                            || item_artist.contains(&expected_artist)
                            || expected_artist.contains(&item_artist);
                        if !title_ok || !artist_ok {
                            continue;
                        }
                        let dur_diff = match (track.duration_secs, item.duration) {
                            (Some(exp), Some(got)) if exp > 0 && got > 0.0 => {
                                (exp as f64 - got).abs()
                            }
                            _ => 0.0,
                        };
                        if dur_diff > 8.0 {
                            continue;
                        }
                        if let Some(synced) = item.synced_lyrics.filter(|s| !s.trim().is_empty())
                            && best_synced
                                .as_ref()
                                .is_none_or(|(best_diff, _)| dur_diff < *best_diff)
                        {
                            best_synced = Some((dur_diff, synced));
                        }
                        if plain_out.is_none()
                            && let Some(plain) = item.plain_lyrics.filter(|s| !s.trim().is_empty())
                        {
                            plain_out = Some(plain);
                        }
                    }

                    if let Some((_, synced)) = best_synced {
                        synced_out = Some(synced);
                    }
                }
            }

            if synced_out.is_some() || plain_out.is_some() {
                Some((synced_out, plain_out))
            } else {
                None
            }
        };

        let (bl_res, lp_res, ytm_res, lrc_res) =
            tokio::join!(bl_fut, lp_fut, ytm_fut, lrclib_fut);
        let bini_res = if lp_res.is_none() {
            self.fetch_lyricsplus_from_url(
                super::lyrics_word::BINILYRICS_URL,
                track,
                &artist_q,
                &clean_title,
                true,
            )
            .await
        } else {
            None
        };
        let mut options: Vec<LyricsSourceOption> = Vec::new();

        let push_synced_provider =
            |options: &mut Vec<LyricsSourceOption>, id: &str, label: &str, mut lines: Vec<crate::models::SyncedLyricLine>| {
                if lines.is_empty() {
                    return;
                }
                let has_real_words = lines.iter().any(|l| !l.words.is_empty());
                ensure_word_timings(&mut lines);
                enrich_romanization(&mut lines);
                options.push(LyricsSourceOption {
                    id: id.into(),
                    label: label.into(),
                    sync_kind: if has_real_words {
                        LyricsSyncKind::Word
                    } else {
                        LyricsSyncKind::Line
                    },
                    data: LyricsData::Synced(lines),
                });
            };

        if let Some(lines) = bl_res {
            push_synced_provider(&mut options, "better_lyrics", "Better Lyrics", lines);
        }
        if let Some(lines) = lp_res {
            push_synced_provider(&mut options, "lyricsplus", "LyricsPlus", lines);
        }
        if let Some(lines) = bini_res {
            push_synced_provider(&mut options, "binilyrics", "BiniLyrics", lines);
        }

        if let Some(data) = ytm_res {
            match data {
                LyricsData::Synced(mut lines) if !lines.is_empty() => {
                    ensure_word_timings(&mut lines);
                    enrich_romanization(&mut lines);
                    options.push(LyricsSourceOption {
                        id: "ytm_synced".into(),
                        label: "YouTube Music".into(),
                        sync_kind: LyricsSyncKind::Line,
                        data: LyricsData::Synced(lines),
                    });
                }
                LyricsData::Plain(text) if !text.trim().is_empty() => {
                    options.push(LyricsSourceOption {
                        id: "ytm_plain".into(),
                        label: "YouTube Music".into(),
                        sync_kind: LyricsSyncKind::Plain,
                        data: LyricsData::Plain(text),
                    });
                }
                _ => {}
            }
        }

        if let Some((synced_opt, plain_opt)) = lrc_res {
            if let Some(synced) = synced_opt.filter(|s| !s.trim().is_empty()) {
                let mut lines = parse_lrc(&synced);
                if !lines.is_empty() {
                    let has_elrc = lines.iter().any(|l| !l.words.is_empty());
                    ensure_word_timings(&mut lines);
                    enrich_romanization(&mut lines);
                    options.push(LyricsSourceOption {
                        id: "lrclib_synced".into(),
                        label: "LRCLIB".into(),
                        sync_kind: if has_elrc {
                            LyricsSyncKind::Word
                        } else {
                            LyricsSyncKind::Line
                        },
                        data: LyricsData::Synced(lines),
                    });
                }
            }
            if let Some(plain) = plain_opt.filter(|s| !s.trim().is_empty()) {
                options.push(LyricsSourceOption {
                    id: "lrclib_plain".into(),
                    label: "LRCLIB".into(),
                    sync_kind: LyricsSyncKind::Plain,
                    data: LyricsData::Plain(plain),
                });
            }
        }

        options.sort_by_key(|opt| match opt.sync_kind {
            LyricsSyncKind::Word => 0u8,
            LyricsSyncKind::Line => 1u8,
            LyricsSyncKind::Plain => 2u8,
        });

        Ok(options)
    }

    pub async fn fetch_lyrics(&self, video_id: &str) -> Result<String, String> {
        if let Ok(details) = self.innertube.fetch_music_details(video_id).await
            && let Some(id) = details.lyrics_browse_id
            && let Ok(lyrics) = self.innertube.fetch_lyrics(&id).await
            && !lyrics.trim().is_empty()
        {
            return Ok(lyrics);
        }

        if let Ok(ytm) = self.primary().await
            && let Ok(lyrics_id) = ytm.get_lyrics_id(VideoID::from_raw(video_id)).await
            && let Ok(lyrics) = ytm.get_lyrics(lyrics_id).await
        {
            let text = lyrics.lyrics.trim().to_string();
            if !text.is_empty() {
                return Ok(text);
            }
        }

        Err(String::from("No hay letras disponibles para esta pista."))
    }

}

pub(super) fn best_from_sources(sources: &[LyricsSourceOption]) -> Option<LyricsData> {
    let mut line_fallback: Option<&LyricsData> = None;
    let mut plain_fallback: Option<&LyricsData> = None;
    for source in sources {
        match (&source.data, &source.sync_kind) {
            (LyricsData::Synced(lines), LyricsSyncKind::Word) if !lines.is_empty() => {
                return Some(source.data.clone());
            }
            (LyricsData::Synced(lines), _)
                if !lines.is_empty() && line_fallback.is_none() =>
            {
                line_fallback = Some(&source.data);
            }
            (LyricsData::Plain(text), _)
                if !text.trim().is_empty() && plain_fallback.is_none() =>
            {
                plain_fallback = Some(&source.data);
            }
            _ => {}
        }
    }
    line_fallback.or(plain_fallback).cloned()
}

fn find_ascii_case_insensitive(haystack: &str, needle: &str) -> Option<usize> {
    let hay = haystack.as_bytes();
    let needle = needle.as_bytes();
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    hay.windows(needle.len())
        .position(|window| window.eq_ignore_ascii_case(needle))
}

pub(super) fn strip_lyrics_query_noise(title: &str) -> String {
    let mut out = title.trim().to_string();
    for (open, close) in [('(', ')'), ('[', ']')] {
        while let Some(start) = out.find(open) {
            let Some(rel_end) = out[start..].find(close) else {
                break;
            };
            let end = start + rel_end;
            let inner = out[start + 1..end].to_lowercase();
            let is_noise = inner.starts_with("feat")
                || inner.starts_with("ft.")
                || inner.starts_with("ft ")
                || inner.starts_with("con ")
                || inner.starts_with("with ")
                || inner.contains("remaster")
                || inner.contains("single version")
                || inner.contains("album version")
                || inner.contains("official");
            if is_noise {
                out.replace_range(start..=end, " ");
            } else {
                break;
            }
        }
    }
    if let Some(pos) = find_ascii_case_insensitive(&out, " feat.") {
        out.truncate(pos);
    } else if let Some(pos) = find_ascii_case_insensitive(&out, " ft.") {
        out.truncate(pos);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(super) fn normalize_lyrics_match(s: &str) -> String {
    strip_lyrics_query_noise(s)
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
