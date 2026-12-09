#[cfg(feature = "js-solver")]
use std::collections::HashMap;
use std::sync::OnceLock;
#[cfg(feature = "js-solver")]
use std::sync::RwLock;
#[cfg(feature = "js-solver")]
use std::time::{Duration, Instant};

#[cfg(feature = "js-solver")]
const PLAYER_JS_TTL: Duration = Duration::from_secs(6 * 60 * 60);
#[cfg(feature = "js-solver")]
const MAX_PLAYER_JS_BYTES: u64 = 8 * 1024 * 1024;
#[cfg(feature = "js-solver")]
const WEB_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/133.0.0.0 Safari/537.36";

#[cfg(feature = "js-solver")]
struct CachedPlayerJs {
    fetched_at: Instant,
    source: String,
}

pub struct JsChallengeSolver {
    #[cfg(feature = "js-solver")]
    player_js: RwLock<Option<CachedPlayerJs>>,
    #[cfg(feature = "js-solver")]
    n_cache: RwLock<HashMap<String, String>>,
}

static GLOBAL_SOLVER: OnceLock<JsChallengeSolver> = OnceLock::new();

impl JsChallengeSolver {
    pub fn global() -> &'static Self {
        GLOBAL_SOLVER.get_or_init(|| Self {
            #[cfg(feature = "js-solver")]
            player_js: RwLock::new(None),
            #[cfg(feature = "js-solver")]
            n_cache: RwLock::new(HashMap::new()),
        })
    }

    pub async fn decipher_format_url(
        &self,
        http: &reqwest::Client,
        direct_url: Option<&str>,
        signature_cipher: Option<&str>,
        transform_n: bool,
    ) -> Result<String, String> {
        #[cfg(not(feature = "js-solver"))]
        {
            let _ = (http, signature_cipher, transform_n);
            direct_url
                .map(str::to_string)
                .ok_or_else(|| "JS solver feature is disabled".to_string())
        }

        #[cfg(feature = "js-solver")]
        {
            let mut url_str = if let Some(u) = direct_url {
                u.to_string()
            } else if let Some(cipher) = signature_cipher {
                let (base_url, sig, sp) = parse_signature_cipher(cipher)
                    .ok_or_else(|| "Invalid signatureCipher payload".to_string())?;
                let js = self.get_player_js(http).await?;
                let script = extract_sig_decipher_script(&js, &sig)
                    .ok_or_else(|| "Could not locate signature decipher function in base.js".to_string())?;
                let decoded_sig = eval_js_sandboxed_async(script, 500).await?;
                let mut parsed = reqwest::Url::parse(&base_url)
                    .map_err(|e| format!("Invalid cipher URL: {e}"))?;
                parsed.query_pairs_mut().append_pair(&sp, &decoded_sig);
                parsed.into()
            } else {
                return Err("Format has neither url nor signatureCipher".to_string());
            };

            if transform_n
                && let Ok(mut parsed) = reqwest::Url::parse(&url_str)
            {
                let n_val = parsed
                    .query_pairs()
                    .find(|(k, _)| k == "n")
                    .map(|(_, v)| v.into_owned());
                if let Some(n_input) = n_val {
                    match self.solve_n_param(http, &n_input).await {
                        Ok(n_out) if !n_out.is_empty() && n_out != n_input => {
                            let pairs: Vec<(String, String)> = parsed
                                .query_pairs()
                                .map(|(k, v)| {
                                    if k == "n" {
                                        ("n".to_string(), n_out.clone())
                                    } else {
                                        (k.into_owned(), v.into_owned())
                                    }
                                })
                                .collect();
                            parsed.query_pairs_mut().clear().extend_pairs(pairs);
                            url_str = parsed.into();
                        }
                        Ok(_) => {}
                        Err(err) => {
                            eprintln!(
                                "[gyro] no se pudo transformar el parámetro n, la URL se usará sin transformar: {err}"
                            );
                        }
                    }
                }
            }

            Ok(url_str)
        }
    }

    #[cfg(feature = "js-solver")]
    async fn solve_n_param(&self, http: &reqwest::Client, n_input: &str) -> Result<String, String> {
        if let Ok(cache) = self.n_cache.read()
            && let Some(cached) = cache.get(n_input)
        {
            return Ok(cached.clone());
        }

        let js = self.get_player_js(http).await?;
        let script = extract_n_transform_script(&js, n_input)
            .ok_or_else(|| "Could not locate n-transform function in base.js".to_string())?;
        let out = eval_js_sandboxed_async(script, 500).await?;
        if let Ok(mut cache) = self.n_cache.write() {
            if cache.len() > 256 {
                cache.clear();
            }
            cache.insert(n_input.to_string(), out.clone());
        }
        Ok(out)
    }

    #[cfg(feature = "js-solver")]
    async fn get_player_js(&self, http: &reqwest::Client) -> Result<String, String> {
        if let Ok(guard) = self.player_js.read()
            && let Some(ref cached) = *guard
            && cached.fetched_at.elapsed() < PLAYER_JS_TTL
        {
            return Ok(cached.source.clone());
        }

        let iframe_response = http
            .get("https://www.youtube.com/iframe_api")
            .header("User-Agent", WEB_UA)
            .timeout(Duration::from_secs(6))
            .send()
            .await
            .map_err(|e| format!("Failed to fetch YouTube iframe_api: {e}"))?;
        if !iframe_response.status().is_success() {
            return Err(format!(
                "YouTube iframe_api returned HTTP {}",
                iframe_response.status()
            ));
        }
        let iframe_html = iframe_response
            .text()
            .await
            .map_err(|e| format!("Failed to read iframe_api: {e}"))?;

        let js_url = extract_base_js_url(&iframe_html)
            .ok_or_else(|| "Could not extract base.js URL from YouTube iframe_api".to_string())?;

        let js_response = http
            .get(&js_url)
            .header("User-Agent", WEB_UA)
            .timeout(Duration::from_secs(10))
            .send()
            .await
            .map_err(|e| format!("Failed to fetch YouTube base.js: {e}"))?;
        if !js_response.status().is_success() {
            return Err(format!(
                "YouTube base.js returned HTTP {} for {js_url}",
                js_response.status()
            ));
        }
        if js_response
            .content_length()
            .is_some_and(|len| len > MAX_PLAYER_JS_BYTES)
        {
            return Err(format!("YouTube base.js exceeds {MAX_PLAYER_JS_BYTES} bytes"));
        }
        let source = js_response
            .text()
            .await
            .map_err(|e| format!("Failed to read YouTube base.js: {e}"))?;
        if !looks_like_player_js(&source) {
            return Err(format!(
                "YouTube base.js at {js_url} is missing the decipher helpers"
            ));
        }

        if let Ok(mut guard) = self.player_js.write() {
            *guard = Some(CachedPlayerJs {
                fetched_at: Instant::now(),
                source: source.clone(),
            });
        }
        if let Ok(mut cache) = self.n_cache.write() {
            cache.clear();
        }
        Ok(source)
    }
}

#[cfg(feature = "js-solver")]
fn looks_like_player_js(source: &str) -> bool {
    source.contains("enhanced_except_") || source.contains("a=a.split(")
}

#[cfg_attr(not(feature = "js-solver"), allow(dead_code))]
pub(crate) fn extract_base_js_url(html: &str) -> Option<String> {
    for marker in ["/s/player/", r"s\/player\/"] {
        let mut search_from = 0usize;
        while let Some(relative) = html[search_from..].find(marker) {
            let hash_start = search_from + relative + marker.len();
            let hash: String = html[hash_start..]
                .chars()
                .take_while(|c| c.is_ascii_hexdigit())
                .collect();
            if hash.len() >= 8 {
                return Some(format!(
                    "https://www.youtube.com/s/player/{}/player_ias.vflset/en_US/base.js",
                    &hash[..8]
                ));
            }
            search_from = hash_start;
        }
    }
    None
}

#[cfg_attr(not(feature = "js-solver"), allow(dead_code))]
pub(crate) fn parse_signature_cipher(cipher: &str) -> Option<(String, String, String)> {
    let mut url = None;
    let mut sig = None;
    let mut sp = String::from("sig");

    for (k, v) in reqwest::Url::parse(&format!("https://dummy.invalid/?{cipher}"))
        .ok()?
        .query_pairs()
    {
        match k.as_ref() {
            "url" => url = Some(v.into_owned()),
            "s" => sig = Some(v.into_owned()),
            "sp" if !v.is_empty() => {
                sp = v.into_owned();
            }
            _ => {}
        }
    }
    Some((url?, sig?, sp))
}

#[cfg(feature = "js-solver")]
fn extract_balanced_block(src: &str, open_brace_idx: usize) -> Option<&str> {
    let bytes = src.as_bytes();
    if bytes.get(open_brace_idx) != Some(&b'{') {
        return None;
    }
    let mut depth = 0i32;
    let mut in_str: Option<u8> = None;
    let mut escaped = false;

    for (rel, &b) in bytes[open_brace_idx..].iter().enumerate() {
        if let Some(q) = in_str {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == q {
                in_str = None;
            }
            continue;
        }
        match b {
            b'"' | b'\'' => in_str = Some(b),
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&src[open_brace_idx..=open_brace_idx + rel]);
                }
            }
            _ => {}
        }
    }
    None
}

#[cfg(feature = "js-solver")]
pub(crate) fn extract_sig_decipher_script(base_js: &str, sig: &str) -> Option<String> {
    let needle = "a=a.split(\"\")";
    let pos = base_js.find(needle)?;
    let prefix = &base_js[..pos];
    let fn_start = prefix.rfind("function(")?;
    let open_brace = base_js[fn_start..].find('{')? + fn_start;
    let body = extract_balanced_block(base_js, open_brace)?;

    let mut helpers: Vec<String> = Vec::new();
    for stmt in body.split(';') {
        if helpers.len() >= 6 {
            break;
        }
        let Some(dot) = stmt.find('.') else {
            continue;
        };
        let obj = stmt[..dot].trim_start_matches(['{', '\n', ' ']);
        if obj.is_empty()
            || obj == "a"
            || obj.len() > 6
            || !obj
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
            || helpers.iter().any(|existing| existing.contains(&format!("var {obj}=")))
        {
            continue;
        }
        let decl = format!("var {obj}={{");
        if let Some(h_pos) = base_js.find(&decl)
            && let Some(h_brace) = base_js[h_pos..].find('{')
            && let Some(h_block) = extract_balanced_block(base_js, h_pos + h_brace)
        {
            helpers.push(format!("var {obj}={h_block};"));
        }
    }

    let helper_def = helpers.join("");
    let sig_json = serde_json::to_string(sig).ok()?;
    Some(format!(
        "{helper_def}var __decipher=function(a){body};__decipher({sig_json});"
    ))
}

#[cfg(feature = "js-solver")]
pub(crate) fn extract_n_transform_script(base_js: &str, n_val: &str) -> Option<String> {
    let marker = "enhanced_except_";
    let marker_pos = base_js.find(marker)?;
    let mut window_start = marker_pos.saturating_sub(25_000);
    while window_start < marker_pos && !base_js.is_char_boundary(window_start) {
        window_start += 1;
    }
    let prefix = &base_js[window_start..marker_pos];
    let rel_fn = prefix.rfind("function(a){var b=a.split(\"\")")?;
    let abs_fn = window_start + rel_fn;
    let open_brace = base_js[abs_fn..].find('{')? + abs_fn;
    let body = extract_balanced_block(base_js, open_brace)?;
    let n_json = serde_json::to_string(n_val).ok()?;
    Some(format!("var __ntrans=function(a){body};__ntrans({n_json});"))
}

#[cfg(feature = "js-solver")]
async fn eval_js_sandboxed_async(script: String, timeout_ms: u64) -> Result<String, String> {
    tokio::task::spawn_blocking(move || eval_js_sandboxed(&script, timeout_ms))
        .await
        .map_err(|e| format!("QuickJS worker join failed: {e}"))?
}

#[cfg(feature = "js-solver")]
pub(crate) fn eval_js_sandboxed(script: &str, timeout_ms: u64) -> Result<String, String> {
    use rquickjs::{Context, Runtime};

    let rt = Runtime::new().map_err(|e| format!("QuickJS runtime init failed: {e}"))?;
    rt.set_memory_limit(16 * 1024 * 1024);
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    rt.set_interrupt_handler(Some(Box::new(move || Instant::now() >= deadline)));

    let ctx = Context::full(&rt).map_err(|e| format!("QuickJS context init failed: {e}"))?;
    ctx.with(|ctx| {
        ctx.eval::<String, _>(script)
            .map_err(|e| format!("QuickJS eval error: {e}"))
    })
}

#[cfg(test)]
mod tests {
    use super::{extract_base_js_url, parse_signature_cipher};

    #[test]
    fn parses_signature_cipher_and_base_js_url() {
        let cipher = "s=abc123&sp=sig&url=https%3A%2F%2Frr1.googlevideo.com%2Fvideoplayback%3Fid%3D1";
        let (url, sig, sp) = parse_signature_cipher(cipher).expect("should parse cipher");
        assert_eq!(url, "https://rr1.googlevideo.com/videoplayback?id=1");
        assert_eq!(sig, "abc123");
        assert_eq!(sp, "sig");

        let escaped = r#"var scriptUrl = 'https:\/\/www.youtube.com\/s\/player\/65ba00d2\/www-widgetapi.vflset\/www-widgetapi.js';"#;
        assert_eq!(
            extract_base_js_url(escaped).as_deref(),
            Some("https://www.youtube.com/s/player/65ba00d2/player_ias.vflset/en_US/base.js")
        );

        let plain = r#"var scriptUrl = 'https://www.youtube.com/s/player/1c0e5a4b/www-widgetapi.vflset/www-widgetapi.js';"#;
        assert_eq!(
            extract_base_js_url(plain).as_deref(),
            Some("https://www.youtube.com/s/player/1c0e5a4b/player_ias.vflset/en_US/base.js")
        );

        assert!(extract_base_js_url("var scriptUrl = 'https://example.com/app.js';").is_none());
        assert!(extract_base_js_url(r#"\/s\/player\/zzzz\/x.js"#).is_none());
    }

    #[cfg(feature = "js-solver")]
    #[test]
    fn quickjs_sandbox_executes_decipher_and_aborts_infinite_loop() {
        use super::eval_js_sandboxed;

        let res = eval_js_sandboxed(
            r#"var f=function(a){return a.split("").reverse().join("");};f("oryg");"#,
            500,
        )
        .expect("should evaluate JS");
        assert_eq!(res, "gyro");

        let err = eval_js_sandboxed("while(true){}", 40);
        assert!(err.is_err(), "infinite loop must be interrupted by timeout");
    }

    #[cfg(feature = "js-solver")]
    #[test]
    fn extracts_and_evaluates_signature_and_n_scripts_from_player_js() {
        use super::{eval_js_sandboxed, extract_n_transform_script, extract_sig_decipher_script};

        let legacy = r#"var XY={r:function(a){a.reverse()},s:function(a,b){a.splice(0,b)}};
var P=function(a){a=a.split("");XY.s(a,2);XY.r(a,0);return a.join("")};
var N=function(a){var b=a.split("");b.reverse();return b.join("")};
var z="enhanced_except_";"#;

        let sig_script = extract_sig_decipher_script(legacy, "abcdef").expect("sig script");
        assert_eq!(eval_js_sandboxed(&sig_script, 500).unwrap(), "fedc");

        let n_script = extract_n_transform_script(legacy, "abc").expect("n script");
        assert_eq!(eval_js_sandboxed(&n_script, 500).unwrap(), "cba");
    }

    #[cfg(feature = "js-solver")]
    #[test]
    fn rejects_player_js_without_decipher_helpers() {
        use super::looks_like_player_js;

        assert!(looks_like_player_js(r#"var f=function(a){a=a.split("");return a};"#));
        assert!(!looks_like_player_js("window.ytcfg={\"key\":\"value\"};"));
    }

    #[cfg(feature = "js-solver")]
    #[tokio::test]
    #[ignore = "requiere red: consulta YouTube en vivo"]
    async fn live_player_js_is_reachable_from_the_iframe_api() {
        use super::looks_like_player_js;

        let client = reqwest::Client::new();
        let iframe = client
            .get("https://www.youtube.com/iframe_api")
            .send()
            .await
            .expect("iframe_api")
            .text()
            .await
            .expect("iframe body");
        let url = extract_base_js_url(&iframe).expect("base.js url");
        assert!(url.contains("/player_ias.vflset/"), "{url}");

        let response = client.get(&url).send().await.expect("base.js request");
        assert!(response.status().is_success(), "{}", response.status());
        let js = response.text().await.expect("base.js body");
        assert!(looks_like_player_js(&js), "player js sin marcadores conocidos");
    }
}
