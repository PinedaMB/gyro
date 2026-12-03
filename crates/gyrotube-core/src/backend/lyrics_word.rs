use std::time::Duration;

use serde_json::Value;

use super::lyrics::strip_lyrics_query_noise;
use super::Backend;
use crate::models::{LyricWord, SyncedLyricLine, Track};

const BETTER_LYRICS_URL: &str = "https://lyrics-api.boidu.dev/getLyrics";
pub(crate) const LYRICSPLUS_URL: &str = "https://lyricsplus.prjktla.my.id/v2/lyrics/get";
pub(crate) const BINILYRICS_URL: &str = "https://lyricsplus.binimum.org/v2/lyrics/get";
const LYRICSPLUS_MIRRORS: [&str; 2] = [LYRICSPLUS_URL, BINILYRICS_URL];

fn value_as_f64(val: Option<&Value>) -> Option<f64> {
    match val? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
}

pub(crate) fn parse_ttml_timestamp(raw: &str) -> Option<f64> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    if let Some(secs_str) = s.strip_suffix('s')
        && !secs_str.ends_with('m')
    {
        return secs_str.trim().parse::<f64>().ok();
    }
    if let Some(ms_str) = s.strip_suffix("ms") {
        return ms_str.trim().parse::<f64>().ok().map(|v| v / 1000.0);
    }
    let parts: Vec<&str> = s.split(':').collect();
    match parts.len() {
        1 => parts[0].parse::<f64>().ok(),
        2 => {
            let mins = parts[0].parse::<f64>().ok()?;
            let secs = parts[1].parse::<f64>().ok()?;
            Some(mins * 60.0 + secs)
        }
        3 => {
            let hours = parts[0].parse::<f64>().ok()?;
            let mins = parts[1].parse::<f64>().ok()?;
            let secs = parts[2].parse::<f64>().ok()?;
            Some(hours * 3600.0 + mins * 60.0 + secs)
        }
        _ => None,
    }
}

fn decode_xml_entities(input: &str) -> String {
    input
        .replace("&amp;", "&")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
}

fn extract_xml_attr<'a>(attrs: &'a str, name: &str) -> Option<&'a str> {
    for quote in ['"', '\''] {
        let needle = format!("{name}={quote}");
        if let Some(pos) = attrs.find(&needle) {
            let after = &attrs[pos + needle.len()..];
            if let Some(end) = after.find(quote) {
                return Some(&after[..end]);
            }
        }
    }
    None
}

fn strip_xml_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    decode_xml_entities(&out)
}

/// Finds the byte index of the matching `</span>` for a `<span>` whose body starts at `s`,
/// properly tracking nested `<span ...>...</span>` tags.
fn find_matching_span_close(s: &str) -> Option<usize> {
    let mut depth: usize = 0;
    let mut pos: usize = 0;
    while pos < s.len() {
        let rest = &s[pos..];
        let next_open = rest.find("<span").and_then(|idx| {
            let after = &rest[idx + 5..];
            if after.starts_with(|c: char| c.is_whitespace() || c == '>' || c == '/') {
                Some(idx)
            } else {
                None
            }
        });
        let next_close = rest.find("</span>");
        match (next_open, next_close) {
            (Some(o), Some(c)) if o < c => {
                // Skip self-closing `<span ... />` without incrementing depth
                let after_open = &rest[o + 5..];
                let gt = after_open.find('>')?;
                let is_self_closing = after_open[..gt].trim_end().ends_with('/');
                if !is_self_closing {
                    depth += 1;
                }
                pos += o + 5 + gt + 1;
            }
            (_, Some(c)) => {
                if depth == 0 {
                    return Some(pos + c);
                }
                depth -= 1;
                pos += c + 7;
            }
            _ => return None,
        }
    }
    None
}

type BgFragment = (Option<f64>, Option<f64>, String);

/// Extracts timed word `<span>` elements from a TTML fragment, separating out
/// `<span ttm:role="x-bg">` background vocal blocks as well as `x-translation` / `x-roman`.
fn extract_ttml_spans(
    fragment: &str,
    words: &mut Vec<LyricWord>,
    full_text: &mut String,
    bg_fragments: Option<&mut Vec<BgFragment>>,
    mut romanized_parts: Option<&mut Vec<String>>,
    mut translation_parts: Option<&mut Vec<String>>,
) {
    let mut bg_out = bg_fragments;
    let mut span_cursor = fragment;

    while let Some(s_idx) = span_cursor.find("<span") {
        let between = &span_cursor[..s_idx];
        if !between.is_empty() && !words.is_empty() {
            let plain_between = strip_xml_tags(between);
            if plain_between.chars().all(|c| c.is_whitespace())
                && !plain_between.is_empty()
                && let Some(last) = words.last_mut()
                && !last.text.ends_with(' ')
            {
                last.text.push(' ');
                full_text.push(' ');
            }
        }

        let after_s = &span_cursor[s_idx + 5..];
        if !after_s.starts_with(|c: char| c.is_whitespace() || c == '>' || c == '/') {
            span_cursor = after_s;
            continue;
        }
        let Some(s_tag_end) = after_s.find('>') else {
            break;
        };
        let s_attrs = &after_s[..s_tag_end];
        if s_attrs.trim_end().ends_with('/') {
            span_cursor = &after_s[s_tag_end + 1..];
            continue;
        }
        let s_body_start = &after_s[s_tag_end + 1..];
        let Some(s_close_idx) = find_matching_span_close(s_body_start) else {
            break;
        };
        let s_body = &s_body_start[..s_close_idx];
        span_cursor = &s_body_start[s_close_idx + 7..];

        let role = extract_xml_attr(s_attrs, "ttm:role").unwrap_or("");
        if role == "x-roman" {
            let clean = strip_xml_tags(s_body)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if !clean.is_empty()
                && let Some(out) = romanized_parts.as_deref_mut()
            {
                out.push(clean);
            }
            continue;
        }
        if role == "x-translation" {
            let clean = strip_xml_tags(s_body)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if !clean.is_empty()
                && let Some(out) = translation_parts.as_deref_mut()
            {
                out.push(clean);
            }
            continue;
        }
        if role == "x-bg" {
            if let Some(bg_list) = bg_out.as_deref_mut() {
                let bg_begin = extract_xml_attr(s_attrs, "begin").and_then(parse_ttml_timestamp);
                let bg_end = extract_xml_attr(s_attrs, "end").and_then(parse_ttml_timestamp);
                bg_list.push((bg_begin, bg_end, s_body.to_string()));
            }
            continue;
        }

        // If this is a generic wrapper span containing nested timed spans, recurse into it
        if s_body.contains("<span") {
            extract_ttml_spans(
                s_body,
                words,
                full_text,
                bg_out.as_deref_mut(),
                romanized_parts.as_deref_mut(),
                translation_parts.as_deref_mut(),
            );
            continue;
        }

        let begin = extract_xml_attr(s_attrs, "begin").and_then(parse_ttml_timestamp);
        let end = extract_xml_attr(s_attrs, "end").and_then(parse_ttml_timestamp);
        let word_text = decode_xml_entities(s_body);

        if let Some(start_secs) = begin
            && !word_text.is_empty()
        {
            let end_secs = end.unwrap_or(start_secs + 0.35).max(start_secs + 0.05);
            full_text.push_str(&word_text);
            words.push(LyricWord {
                start_secs,
                end_secs,
                text: word_text,
            });
        }
    }
}

fn update_song_part_from_gap(gap: &str, current: &mut Option<String>) {
    let last_open = gap.rfind("<div").filter(|&idx| {
        gap[idx + 4..].starts_with(|c: char| c.is_whitespace() || c == '>')
    });
    let last_close = gap.rfind("</div>");
    match (last_open, last_close) {
        (Some(open_idx), Some(close_idx)) if close_idx > open_idx => {
            *current = None;
        }
        (Some(open_idx), _) => {
            let after = &gap[open_idx + 4..];
            if let Some(gt) = after.find('>') {
                let attrs = &after[..gt];
                *current = extract_xml_attr(attrs, "itunes:songPart")
                    .map(decode_xml_entities)
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
            }
        }
        (None, Some(_)) => {
            *current = None;
        }
        (None, None) => {}
    }
}

fn is_group_agent_id(id: &str) -> bool {
    matches!(
        id.trim().to_ascii_lowercase().as_str(),
        "v1000" | "group" | "all" | "both" | "chorus"
    )
}

fn extract_ttml_group_agents(xml: &str) -> std::collections::HashSet<String> {
    let mut group_ids = std::collections::HashSet::new();
    let mut cursor = xml;
    while let Some(idx) = cursor.find("<ttm:agent") {
        let after = &cursor[idx + 10..];
        if !after.starts_with(|c: char| c.is_whitespace()) {
            cursor = after;
            continue;
        }
        let Some(tag_end) = after.find('>') else {
            break;
        };
        let attrs = &after[..tag_end];
        cursor = &after[tag_end + 1..];

        let agent_type = extract_xml_attr(attrs, "type").map(|s| s.trim().to_ascii_lowercase());
        if matches!(agent_type.as_deref(), Some("group" | "other"))
            && let Some(id) = extract_xml_attr(attrs, "xml:id")
                .or_else(|| extract_xml_attr(attrs, "id"))
                .map(str::trim)
                .filter(|s| !s.is_empty())
        {
            group_ids.insert(id.to_string());
        }
    }
    group_ids
}

fn normalize_agent(raw: &str, group_ids: &std::collections::HashSet<String>) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if group_ids.contains(trimmed) || is_group_agent_id(trimmed) {
        Some("group".to_string())
    } else {
        Some(trimmed.to_string())
    }
}

#[cfg(test)]
pub(crate) fn parse_ttml(xml: &str) -> Option<Vec<SyncedLyricLine>> {
    parse_ttml_inner(xml, false)
}

fn parse_ttml_inner(xml: &str, allow_line_only: bool) -> Option<Vec<SyncedLyricLine>> {
    let group_agents = extract_ttml_group_agents(xml);
    let mut lines = Vec::new();
    let mut has_word_sync = false;
    let mut cursor = xml;
    let mut current_song_part: Option<String> = None;

    while let Some(p_idx) = cursor.find("<p") {
        update_song_part_from_gap(&cursor[..p_idx], &mut current_song_part);
        let after_p = &cursor[p_idx + 2..];
        // Ensure it's `<p ` or `<p>` (not `<param` etc.)
        if !after_p.starts_with(|c: char| c.is_whitespace() || c == '>') {
            cursor = after_p;
            continue;
        }
        let Some(tag_end) = after_p.find('>') else {
            break;
        };
        let p_attrs = &after_p[..tag_end];
        let body_start = &after_p[tag_end + 1..];
        let Some(close_idx) = body_start.find("</p>") else {
            break;
        };
        let p_body = &body_start[..close_idx];
        cursor = &body_start[close_idx + 4..];

        let line_begin = extract_xml_attr(p_attrs, "begin").and_then(parse_ttml_timestamp);
        let line_end = extract_xml_attr(p_attrs, "end").and_then(parse_ttml_timestamp);
        let agent = extract_xml_attr(p_attrs, "ttm:agent")
            .and_then(|raw| normalize_agent(raw, &group_agents));

        let mut words: Vec<LyricWord> = Vec::new();
        let mut full_text = String::new();
        let mut bg_fragments: Vec<(Option<f64>, Option<f64>, String)> = Vec::new();
        let mut romanized_parts: Vec<String> = Vec::new();
        let mut translation_parts: Vec<String> = Vec::new();

        extract_ttml_spans(
            p_body,
            &mut words,
            &mut full_text,
            Some(&mut bg_fragments),
            Some(&mut romanized_parts),
            Some(&mut translation_parts),
        );

        if !words.is_empty() {
            has_word_sync = true;
        }

        let text = if !full_text.trim().is_empty() {
            full_text.split_whitespace().collect::<Vec<_>>().join(" ")
        } else if bg_fragments.is_empty() && romanized_parts.is_empty() && translation_parts.is_empty() {
            strip_xml_tags(p_body)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            String::new()
        };

        let romanized = (!romanized_parts.is_empty()).then(|| romanized_parts.join(" "));
        let translation = (!translation_parts.is_empty()).then(|| translation_parts.join(" "));

        // Collect background vocals (`<span ttm:role="x-bg">`) inside this `<p>`
        let mut combined_bg_words: Vec<LyricWord> = Vec::new();
        let mut combined_bg_parts: Vec<String> = Vec::new();
        let mut combined_bg_begin: Option<f64> = None;
        let mut combined_bg_end: Option<f64> = None;

        for (bg_begin, bg_end, bg_body) in bg_fragments {
            let mut bg_words: Vec<LyricWord> = Vec::new();
            let mut bg_full_text = String::new();
            extract_ttml_spans(&bg_body, &mut bg_words, &mut bg_full_text, None, None, None);
            if !bg_words.is_empty() {
                has_word_sync = true;
            }
            let bg_text = if !bg_full_text.trim().is_empty() {
                bg_full_text.split_whitespace().collect::<Vec<_>>().join(" ")
            } else {
                strip_xml_tags(&bg_body)
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            if bg_text.is_empty() {
                continue;
            }
            if !combined_bg_words.is_empty()
                && let Some(last) = combined_bg_words.last_mut()
                && !last.text.ends_with(' ')
            {
                last.text.push(' ');
            }
            if combined_bg_begin.is_none() {
                combined_bg_begin = bg_begin.or_else(|| bg_words.first().map(|w| w.start_secs));
            }
            if let Some(end) = bg_end.or_else(|| bg_words.last().map(|w| w.end_secs)) {
                combined_bg_end = Some(combined_bg_end.map_or(end, |prev| prev.max(end)));
            }
            combined_bg_words.extend(bg_words);
            combined_bg_parts.push(bg_text);
        }

        let merged_bg_text = if combined_bg_parts.is_empty() {
            None
        } else {
            Some(combined_bg_parts.join(" "))
        };

        if !text.is_empty()
            && let Some(time_secs) = line_begin.or_else(|| words.first().map(|w| w.start_secs))
        {
            let mut end_secs = line_end.or_else(|| words.last().map(|w| w.end_secs));
            if let Some(bg_end) = combined_bg_end {
                end_secs = Some(end_secs.map_or(bg_end, |prev| prev.max(bg_end)));
            }
            lines.push(SyncedLyricLine {
                time_secs,
                end_secs,
                text,
                words,
                romanized,
                is_bg: false,
                bg_text: merged_bg_text,
                bg_words: combined_bg_words,
                agent,
                song_part: current_song_part.clone(),
                translation,
            });
        } else if let Some(bg_text) = merged_bg_text
            && let Some(bg_time) = combined_bg_begin.or(line_begin)
        {
            // Standalone background-only `<p>` block
            let bg_end_secs = combined_bg_end.or(line_end);
            lines.push(SyncedLyricLine {
                time_secs: bg_time,
                end_secs: bg_end_secs,
                text: bg_text,
                words: combined_bg_words,
                romanized,
                is_bg: true,
                bg_text: None,
                bg_words: Vec::new(),
                agent,
                song_part: current_song_part.clone(),
                translation,
            });
        }
    }

    if (allow_line_only || has_word_sync) && !lines.is_empty() {
        lines.sort_by(|a, b| a.time_secs.total_cmp(&b.time_secs));
        Some(lines)
    } else {
        None
    }
}

#[cfg(test)]
pub(crate) fn parse_better_lyrics_response(body: &str) -> Option<Vec<SyncedLyricLine>> {
    parse_better_lyrics_response_inner(body, false)
}

#[cfg(test)]
pub(crate) fn parse_better_lyrics_response_any(body: &str) -> Option<Vec<SyncedLyricLine>> {
    parse_better_lyrics_response_inner(body, true)
}

fn parse_better_lyrics_response_inner(
    body: &str,
    allow_line_only: bool,
) -> Option<Vec<SyncedLyricLine>> {
    let trimmed = body.trim();
    if trimmed.starts_with('<') {
        return parse_ttml_inner(trimmed, allow_line_only);
    }
    let val: Value = serde_json::from_str(trimmed).ok()?;
    if let Some(ttml) = val
        .get("ttml")
        .or_else(|| {
            val.get("data")
                .and_then(|d| d.get("lyrics").or_else(|| d.get("ttml")))
        })
        .and_then(Value::as_str)
    {
        return parse_ttml_inner(ttml, allow_line_only);
    }
    parse_lyricsplus_v2_inner(trimmed, allow_line_only)
}

pub(crate) fn parse_lyricsplus_v2(body: &str) -> Option<Vec<SyncedLyricLine>> {
    parse_lyricsplus_v2_inner(body, false)
}

pub(crate) fn parse_lyricsplus_v2_any(body: &str) -> Option<Vec<SyncedLyricLine>> {
    parse_lyricsplus_v2_inner(body, true)
}

fn parse_lyricsplus_v2_inner(body: &str, allow_line_only: bool) -> Option<Vec<SyncedLyricLine>> {
    let root: Value = serde_json::from_str(body).ok()?;
    let arr = root.get("lyrics").and_then(Value::as_array)?;
    if arr.is_empty() {
        return None;
    }

    let kind = root.get("type").and_then(Value::as_str).unwrap_or("");
    let mut has_word_sync = false;
    let mut has_opposite = false;
    let mut lines = Vec::with_capacity(arr.len());

    for item in arr {
        let raw_tokens = item
            .get("syllabus")
            .and_then(Value::as_array)
            .filter(|a| !a.is_empty())
            .or_else(|| item.get("words").and_then(Value::as_array));

        let mut words = Vec::new();
        let mut rebuilt = String::new();

        if let Some(tokens) = raw_tokens {
            let total = tokens.len();
            for (idx, tok) in tokens.iter().enumerate() {
                let raw_text = tok.get("text").and_then(Value::as_str).unwrap_or("");
                if raw_text.is_empty() {
                    continue;
                }
                let start_ms = value_as_f64(tok.get("time"))
                    .or_else(|| value_as_f64(tok.get("startTime")))
                    .unwrap_or(0.0);
                let dur_ms = value_as_f64(tok.get("duration")).unwrap_or_else(|| {
                    value_as_f64(tok.get("endTime"))
                        .map(|end| (end - start_ms).max(60.0))
                        .unwrap_or(280.0)
                });

                let mut text = raw_text.to_string();
                let is_part = tok
                    .get("isPartOfWord")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                // Add trailing space between separate words if the provider omitted whitespace
                if !is_part && idx + 1 < total && !text.ends_with(char::is_whitespace) {
                    let next_text = tokens[idx + 1]
                        .get("text")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    if !next_text.starts_with(char::is_whitespace)
                        && !next_text.starts_with([',', '.', '!', '?', ';', ':', ')', ']'])
                    {
                        text.push(' ');
                    }
                }

                let start_secs = start_ms / 1000.0;
                let end_secs = start_secs + (dur_ms / 1000.0).max(0.06);
                rebuilt.push_str(&text);
                words.push(LyricWord {
                    start_secs,
                    end_secs,
                    text,
                });
            }
        }

        if !words.is_empty() {
            has_word_sync = true;
        }

        let item_text = item
            .get("text")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("");
        let text = if !item_text.is_empty() {
            item_text.to_string()
        } else {
            rebuilt.trim().to_string()
        };
        if text.is_empty() {
            continue;
        }

        let time_ms = value_as_f64(item.get("time"))
            .or_else(|| value_as_f64(item.get("startTime")))
            .unwrap_or_else(|| words.first().map(|w| w.start_secs * 1000.0).unwrap_or(0.0));
        let dur_ms = value_as_f64(item.get("duration")).unwrap_or(0.0);
        let time_secs = time_ms / 1000.0;
        let end_secs = if dur_ms > 0.0 {
            Some((time_ms + dur_ms) / 1000.0)
        } else {
            words.last().map(|w| w.end_secs)
        };

        let is_bg = item
            .get("isBackground")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let singer = item
            .get("element")
            .and_then(|e| e.get("singer"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let agent = if let Some(s) = singer
            && is_group_agent_id(s)
        {
            Some("group".to_string())
        } else if item.get("isOppositeAligned").and_then(Value::as_bool) == Some(true) {
            has_opposite = true;
            Some("v2".to_string())
        } else {
            singer.map(str::to_string)
        };

        lines.push(SyncedLyricLine {
            time_secs,
            end_secs,
            text,
            words,
            romanized: None,
            is_bg,
            bg_text: None,
            bg_words: Vec::new(),
            agent,
            song_part: None,
            translation: None,
        });
    }

    if (allow_line_only || has_word_sync || kind.eq_ignore_ascii_case("Word")) && !lines.is_empty() {
        if has_opposite {
            for line in &mut lines {
                if line.agent.is_none() {
                    line.agent = Some("v1".to_string());
                }
            }
        }
        lines.sort_by(|a, b| a.time_secs.total_cmp(&b.time_secs));
        Some(lines)
    } else {
        None
    }
}

impl Backend {
    async fn query_better_lyrics_endpoint(
        &self,
        params: &[(&str, String)],
        allow_line_only: bool,
    ) -> Option<Vec<SyncedLyricLine>> {
        let resp = self
            .http
            .get(BETTER_LYRICS_URL)
            .query(params)
            .header(reqwest::header::USER_AGENT, "GyroTube/1.0")
            .timeout(Duration::from_secs(4))
            .send()
            .await
            .ok()?;

        if !resp.status().is_success() {
            return None;
        }
        let body = resp.text().await.ok()?;
        parse_better_lyrics_response_inner(&body, allow_line_only)
    }

    async fn fetch_better_lyrics_ttml_inner(
        &self,
        track: &Track,
        artist_q: &str,
        clean_title: &str,
        allow_line_only: bool,
    ) -> Option<Vec<SyncedLyricLine>> {
        let mut base_params = vec![
            ("s", clean_title.to_string()),
            ("a", artist_q.to_string()),
        ];
        if let Some(dur) = track.duration_secs
            && dur > 0
        {
            base_params.push(("d", dur.to_string()));
        }

        let album_clean = track
            .album
            .as_deref()
            .map(strip_lyrics_query_noise)
            .filter(|s| !s.is_empty());

        if let Some(album_val) = album_clean {
            let mut with_album = base_params.clone();
            with_album.push(("al", album_val));
            if let Some(lines) = self
                .query_better_lyrics_endpoint(&with_album, allow_line_only)
                .await
            {
                return Some(lines);
            }
        }

        self.query_better_lyrics_endpoint(&base_params, allow_line_only)
            .await
    }

    pub(crate) async fn fetch_better_lyrics_ttml(
        &self,
        track: &Track,
        artist_q: &str,
        clean_title: &str,
    ) -> Option<Vec<SyncedLyricLine>> {
        self.fetch_better_lyrics_ttml_inner(track, artist_q, clean_title, false)
            .await
    }

    pub(crate) async fn fetch_better_lyrics_ttml_any(
        &self,
        track: &Track,
        artist_q: &str,
        clean_title: &str,
    ) -> Option<Vec<SyncedLyricLine>> {
        self.fetch_better_lyrics_ttml_inner(track, artist_q, clean_title, true)
            .await
    }

    pub(crate) async fn fetch_lyricsplus_from_url(
        &self,
        url: &str,
        track: &Track,
        artist_q: &str,
        clean_title: &str,
        allow_line_only: bool,
    ) -> Option<Vec<SyncedLyricLine>> {
        let mut params = vec![
            ("title", clean_title.to_string()),
            ("artist", artist_q.to_string()),
        ];
        if let Some(dur) = track.duration_secs
            && dur > 0
        {
            params.push(("duration", dur.to_string()));
        }

        let resp = self
            .http
            .get(url)
            .query(&params)
            .header(reqwest::header::USER_AGENT, "GyroTube/1.0")
            .timeout(Duration::from_secs(3))
            .send()
            .await
            .ok()?;

        if !resp.status().is_success() {
            return None;
        }
        let body = resp.text().await.ok()?;
        if allow_line_only {
            parse_lyricsplus_v2_any(&body)
        } else {
            parse_lyricsplus_v2(&body)
        }
    }

    async fn fetch_lyricsplus_word_lyrics(
        &self,
        track: &Track,
        artist_q: &str,
        clean_title: &str,
    ) -> Option<Vec<SyncedLyricLine>> {
        for mirror in LYRICSPLUS_MIRRORS {
            if let Some(lines) = self
                .fetch_lyricsplus_from_url(mirror, track, artist_q, clean_title, false)
                .await
            {
                return Some(lines);
            }
        }
        None
    }

    pub(crate) async fn fetch_word_synced_lyrics(
        &self,
        track: &Track,
        artist_q: &str,
        clean_title: &str,
    ) -> Option<Vec<SyncedLyricLine>> {
        if clean_title.trim().is_empty() {
            return None;
        }

        // Query Better Lyrics (TTML) and LyricsPlus V2 in parallel for maximum coverage & speed
        let (bl_res, lp_res) = tokio::join!(
            self.fetch_better_lyrics_ttml(track, artist_q, clean_title),
            self.fetch_lyricsplus_word_lyrics(track, artist_q, clean_title)
        );
        bl_res.or(lp_res)
    }
}

/// Ensures every synced line has word-level timing:
/// - Preserves real word/syllable timestamps whenever provided by Better Lyrics / LyricsPlus / ELRC.
/// - For line-only sources (YTM, LRCLIB, Apple Line), distributes sequential non-overlapping
///   per-word timing weighted by character length over a brisk sweep window (~0.75–1.85 s)
///   so the line sweeps continuously from left to right without overlapping words or dragging.
pub(crate) fn ensure_word_timings(lines: &mut [SyncedLyricLine]) {
    let total_lines = lines.len();
    for i in 0..total_lines {
        if !lines[i].words.is_empty() {
            continue;
        }
        let start = lines[i].time_secs;
        let next_start = lines.get(i + 1).map(|l| l.time_secs);
        let char_count = lines[i].text.chars().count().max(1) as f64;
        let est_dur = (char_count * 0.075).clamp(1.2, 5.2);

        let end = match lines[i].end_secs {
            Some(e) if e > start + 0.25 => e,
            _ => match next_start {
                Some(ns) if ns > start + 0.25 => (start + est_dur).min(ns - 0.05).max(start + 0.25),
                _ => start + est_dur,
            },
        };
        lines[i].end_secs = Some(end);

        let tokens: Vec<&str> = lines[i].text.split_whitespace().collect();
        if tokens.is_empty() {
            continue;
        }

        let span = (end - start).max(0.25);
        // Sequential sweep window: crisp left-to-right progression (~0.45–1.05 s)
        let sweep_span = (char_count * 0.028)
            .clamp(0.45, 1.05)
            .min(span * 0.70)
            .max(0.20);
        let sweep_end = start + sweep_span;

        let weights: Vec<f64> = tokens
            .iter()
            .map(|w| (w.chars().count() as f64).max(1.0) + 0.4)
            .collect();
        let total_weight: f64 = weights.iter().sum();

        let count = tokens.len();
        let mut cursor = start;
        let mut words = Vec::with_capacity(count);
        for (idx, (tok, w)) in tokens.iter().zip(weights.iter()).enumerate() {
            let dur = (sweep_span * (*w / total_weight)).max(0.05);
            let word_end = if idx + 1 == count {
                sweep_end.max(cursor + 0.05)
            } else {
                (cursor + dur).min(sweep_end)
            };
            let mut text = (*tok).to_string();
            if idx + 1 < count {
                text.push(' ');
            }
            words.push(LyricWord {
                start_secs: cursor,
                end_secs: word_end,
                text,
            });
            cursor = word_end;
        }
        lines[i].words = words;
    }
}

#[cfg(test)]
mod tests {
    use super::{
        parse_better_lyrics_response, parse_better_lyrics_response_any, parse_lyricsplus_v2,
        parse_ttml,
    };

    #[test]
    fn parses_word_level_syllabus_from_lyricsplus_v2() {
        let json = r#"{
            "type": "Word",
            "lyrics": [
                {
                    "time": 12000.5,
                    "duration": 2400.0,
                    "text": "Hello world",
                    "syllabus": [
                        { "time": 12000.5, "duration": 900, "text": "Hello" },
                        { "time": 13000, "duration": 1400, "text": "world" }
                    ]
                }
            ]
        }"#;
        let lines = parse_lyricsplus_v2(json).expect("should parse word-synced lyrics");
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].words.len(), 2);
        assert_eq!(lines[0].words[0].text, "Hello ");
        assert_eq!(lines[0].words[1].text, "world");
    }

    #[test]
    fn parses_apple_music_ttml_with_preserved_spaces_and_entities() {
        let ttml = r#"<?xml version="1.0" encoding="UTF-8"?>
        <tt xmlns="http://www.w3.org/ns/ttml">
          <body>
            <div>
              <p begin="00:03.520" end="00:07.120">
                <span begin="00:03.520" end="00:04.100">You&apos;re</span>
                <span begin="00:04.100" end="00:04.450">the</span>
                <span begin="00:04.450" end="00:05.100">light</span>
              </p>
            </div>
          </body>
        </tt>"#;
        let lines = parse_ttml(ttml).expect("should parse TTML");
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "You're the light");
        assert_eq!(lines[0].words.len(), 3);
        assert_eq!(lines[0].words[0].text, "You're ");
        assert_eq!(lines[0].words[2].text, "light");
    }

    #[test]
    fn parses_ttml_nested_background_vocals_as_separate_bg_line() {
        let ttml = r#"<tt xmlns="http://www.w3.org/ns/ttml" xmlns:ttm="http://www.w3.org/ns/ttml#metadata">
          <body><div>
            <p begin="00:34.000" end="00:36.000">
              <span begin="00:34.000" end="00:34.400">I&apos;m </span>
              <span begin="00:34.400" end="00:34.700">too </span>
              <span begin="00:34.700" end="00:35.100">hot</span>
              <span ttm:role="x-bg">
                <span begin="00:35.200" end="00:35.500">(Hot </span>
                <span begin="00:35.500" end="00:35.950">damn)</span>
              </span>
            </p>
          </div></body>
        </tt>"#;
        let lines = parse_ttml(ttml).expect("should parse TTML with x-bg");
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "I'm too hot");
        assert!(!lines[0].is_bg);
        assert_eq!(lines[0].words.len(), 3);
        assert_eq!(lines[0].bg_text.as_deref(), Some("(Hot damn)"));
        assert_eq!(lines[0].bg_words.len(), 2);
        assert_eq!(lines[0].bg_words[0].text, "(Hot ");
        assert_eq!(lines[0].bg_words[1].text, "damn)");
    }

    #[test]
    fn parses_better_lyrics_json_wrapped_ttml() {
        let json = r#"{"ttml":"<tt><body><div><p begin=\"0:01.000\" end=\"0:03.000\"><span begin=\"0:01.000\" end=\"0:02.000\">Hi</span> <span begin=\"0:02.000\" end=\"0:03.000\">there</span></p></div></body></tt>"}"#;
        let lines = parse_better_lyrics_response(json).expect("should unwrap TTML");
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].words.len(), 2);
    }

    #[test]
    fn parses_better_lyrics_data_envelope_and_rich_metadata() {
        let json = r#"{
            "success": true,
            "data": {
                "lyrics": "<tt xmlns=\"http://www.w3.org/ns/ttml\" xmlns:ttm=\"http://www.w3.org/ns/ttml#metadata\" xmlns:itunes=\"http://music.apple.com/xmlns/ttml-internal\"><body><div itunes:songPart=\"Chorus\"><p begin=\"00:10.000\" end=\"00:14.000\" ttm:agent=\"v2\"><span begin=\"00:10.000\" end=\"00:11.000\">사랑</span><span begin=\"00:11.000\" end=\"00:12.000\">해</span><span ttm:role=\"x-roman\">saranghae</span><span ttm:role=\"x-translation\">I love you</span></p></div></body></tt>"
            }
        }"#;
        let lines = parse_better_lyrics_response(json).expect("should unwrap data.lyrics TTML");
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "사랑해");
        assert_eq!(lines[0].agent.as_deref(), Some("v2"));
        assert_eq!(lines[0].song_part.as_deref(), Some("Chorus"));
        assert_eq!(lines[0].romanized.as_deref(), Some("saranghae"));
        assert_eq!(lines[0].translation.as_deref(), Some("I love you"));
    }

    #[test]
    fn handles_line_only_ttml_only_when_allowed() {
        let line_only_ttml = r#"<tt><body><div><p begin="00:05.000" end="00:09.000">Only line synced</p></div></body></tt>"#;
        assert!(parse_better_lyrics_response(line_only_ttml).is_none());
        let lines = parse_better_lyrics_response_any(line_only_ttml)
            .expect("should accept line-only TTML when allow_line_only is true");
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "Only line synced");
        assert!(lines[0].words.is_empty());
    }

    #[test]
    fn rejects_line_only_payload_so_ytm_stays_primary_for_line_sync() {
        let json = r#"{
            "type": "Line",
            "lyrics": [
                { "time": 1000, "duration": 2000, "text": "Plain line" }
            ]
        }"#;
        assert!(parse_lyricsplus_v2(json).is_none());
    }

    #[test]
    fn parses_ttml_left_right_and_center_group_agents() {
        let ttml = r#"<tt xmlns="http://www.w3.org/ns/ttml" xmlns:ttm="http://www.w3.org/ns/ttml#metadata">
          <head>
            <metadata>
              <ttm:agent type="person" xml:id="v1"/>
              <ttm:agent type="person" xml:id="v2"/>
              <ttm:agent type="other" xml:id="v1000"/>
              <ttm:agent type="group" xml:id="g1"/>
            </metadata>
          </head>
          <body><div>
            <p begin="00:01.000" end="00:03.000" ttm:agent="v1"><span begin="00:01.000" end="00:03.000">Left line</span></p>
            <p begin="00:04.000" end="00:06.000" ttm:agent="v2"><span begin="00:04.000" end="00:06.000">Right line</span></p>
            <p begin="00:07.000" end="00:09.000" ttm:agent="v1000"><span begin="00:07.000" end="00:09.000">Center one</span></p>
            <p begin="00:10.000" end="00:12.000" ttm:agent="g1"><span begin="00:10.000" end="00:12.000">Center two</span></p>
          </div></body>
        </tt>"#;
        let lines = parse_ttml(ttml).expect("should parse TTML with 3-way agents");
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[0].agent.as_deref(), Some("v1"));
        assert_eq!(lines[1].agent.as_deref(), Some("v2"));
        assert_eq!(lines[2].agent.as_deref(), Some("group"));
        assert_eq!(lines[3].agent.as_deref(), Some("group"));
    }

    #[test]
    fn parses_lyricsplus_opposite_aligned_with_primary_backfill() {
        let json = r#"{
            "type": "Word",
            "lyrics": [
                { "time": 1000, "duration": 2000, "text": "Primary line" },
                { "time": 3500, "duration": 2000, "text": "Opposite line", "isOppositeAligned": true }
            ]
        }"#;
        let lines = parse_lyricsplus_v2(json).expect("should parse opposite alignment");
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].agent.as_deref(), Some("v1"));
        assert_eq!(lines[1].agent.as_deref(), Some("v2"));
    }
}
