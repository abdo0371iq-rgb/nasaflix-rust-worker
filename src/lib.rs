use serde::Serialize;
use serde_json::{json, Value};
use worker::*;

#[derive(Serialize)]
struct EmbedServer {
    id: &'static str,
    name: &'static str,
    tag: &'static str,
    url: String,
}

fn cors_headers(max_age: u32) -> Headers {
    let headers = Headers::new();
    let _ = headers.set("Access-Control-Allow-Origin", "*");
    let _ = headers.set("Access-Control-Allow-Methods", "GET, OPTIONS");
    let _ = headers.set("Access-Control-Allow-Headers", "Content-Type, Authorization");
    let _ = headers.set("Cache-Control", &format!("public, max-age={max_age}"));
    let _ = headers.set("X-Powered-By", "NASAFLIX-Rust-Worker");
    headers
}

fn json_with_cors(value: &Value, status: u16, cache_secs: u32) -> Result<Response> {
    let body = serde_json::to_string(value).unwrap_or_else(|_| "{}".to_string());
    let mut resp = Response::ok(body)?.with_status(status);
    resp = resp.with_headers(cors_headers(cache_secs));
    let _ = resp.headers_mut().set("Content-Type", "application/json; charset=utf-8");
    Ok(resp)
}

fn build_servers(tmdb_id: &str, media_type: &str, season: u32, episode: u32, imdb_id: Option<&str>) -> Vec<EmbedServer> {
    let is_movie = media_type == "movie";
    let s = season.max(1);
    let e = episode.max(1);

    let mut list = vec![
        EmbedServer { id: "vidly", name: "Vidly", tag: "Primary · HD", url: if is_movie { format!("https://vidly.pro/movie/{tmdb_id}") } else { format!("https://vidly.pro/tv/{tmdb_id}/{s}/{e}") } },
        EmbedServer { id: "vidrock", name: "VidRock", tag: "Multi-HLS · HD", url: if is_movie { format!("https://vidrock.net/movie/{tmdb_id}") } else { format!("https://vidrock.net/tv/{tmdb_id}/{s}/{e}") } },
        EmbedServer { id: "racz", name: "Racz", tag: "Fast · HD", url: if is_movie { format!("https://www.racz.to/movie/{tmdb_id}") } else { format!("https://www.racz.to/tv/{tmdb_id}/{s}/{e}") } },
        EmbedServer { id: "vidlink", name: "VidLink", tag: "Fast · HD", url: if is_movie { format!("https://vidlink.pro/movie/{tmdb_id}") } else { format!("https://vidlink.pro/tv/{tmdb_id}/{s}/{e}") } },
        EmbedServer { id: "vsembed", name: "VSEmbed", tag: "Fast", url: if is_movie { format!("https://vsembed.su/embed/movie/{tmdb_id}") } else { format!("https://vsembed.su/embed/tv/{tmdb_id}/{s}/{e}") } },
        EmbedServer { id: "vidsrc_to", name: "VidSrc Auto", tag: "Multi-Sub", url: if is_movie { format!("https://vidsrc.to/embed/movie/{tmdb_id}") } else { format!("https://vidsrc.to/embed/tv/{tmdb_id}/{s}/{e}") } },
        EmbedServer { id: "vidsrc_xyz", name: "VidSrc XYZ", tag: "HD", url: if is_movie { format!("https://vidsrc.xyz/embed/movie/{tmdb_id}") } else { format!("https://vidsrc.xyz/embed/tv/{tmdb_id}/{s}/{e}") } },
        EmbedServer { id: "vidsrc_me", name: "VidSrc ME", tag: "Mirror", url: if is_movie { format!("https://vidsrc.me/embed/movie?tmdb={tmdb_id}") } else { format!("https://vidsrc.me/embed/tv?tmdb={tmdb_id}&season={s}&episode={e}") } },
        EmbedServer { id: "vidsrc_pro", name: "VidSrc Pro", tag: "HD", url: if is_movie { format!("https://vidsrc.pro/embed/movie/{tmdb_id}") } else { format!("https://vidsrc.pro/embed/tv/{tmdb_id}/{s}/{e}") } },
        EmbedServer { id: "autoembed", name: "AutoEmbed", tag: "Multi-Source", url: if is_movie { format!("https://player.autoembed.cc/embed/movie/{tmdb_id}") } else { format!("https://player.autoembed.cc/embed/tv/{tmdb_id}/{s}/{e}") } },
        EmbedServer { id: "multiembed", name: "MultiEmbed", tag: "Multi-Source", url: if is_movie { format!("https://multiembed.mov/?video_id={tmdb_id}&tmdb=1") } else { format!("https://multiembed.mov/?video_id={tmdb_id}&tmdb=1&s={s}&e={e}") } },
        EmbedServer { id: "2embed", name: "2Embed", tag: "Backup", url: if is_movie { format!("https://2embed.cc/embed/{tmdb_id}") } else { format!("https://2embed.cc/embedtv/{tmdb_id}&s={s}&e={e}") } },
        EmbedServer { id: "111movies", name: "111Movies", tag: "HD", url: if is_movie { format!("https://111movies.com/movie/{tmdb_id}") } else { format!("https://111movies.com/tv/{tmdb_id}/{s}/{e}") } },
        EmbedServer { id: "moviesapi", name: "MoviesAPI", tag: "HD", url: if is_movie { format!("https://moviesapi.club/movie/{tmdb_id}") } else { format!("https://moviesapi.club/tv/{tmdb_id}-{s}-{e}") } },
        EmbedServer { id: "smashystream", name: "SmashyStream", tag: "Multi-Source", url: if is_movie { format!("https://player.smashy.stream/movie/{tmdb_id}") } else { format!("https://player.smashy.stream/tv/{tmdb_id}?s={s}&e={e}") } },
        EmbedServer { id: "nontongo", name: "NontonGo", tag: "Mirror", url: if is_movie { format!("https://www.nontongo.win/embed/movie/{tmdb_id}") } else { format!("https://www.nontongo.win/embed/tv/{tmdb_id}/{s}/{e}") } },
        EmbedServer { id: "vidrift", name: "Vidrift", tag: "Auto", url: if is_movie { format!("https://embed.vidrift.net/embed/movie/{tmdb_id}") } else { format!("https://embed.vidrift.net/embed/tv/{tmdb_id}/{s}/{e}") } },
        EmbedServer { id: "vidfast", name: "Vidfast", tag: "Fast", url: if is_movie { format!("https://vidfast.vc/movie/{tmdb_id}") } else { format!("https://vidfast.vc/tv/{tmdb_id}/{s}/{e}") } },
        EmbedServer { id: "vidlove", name: "Vidlove", tag: "Auto", url: if is_movie { format!("https://player.vidlove.cc/embed/movie/{tmdb_id}") } else { format!("https://player.vidlove.cc/embed/tv/{tmdb_id}/{s}/{e}") } },
        EmbedServer { id: "aether", name: "Aether", tag: "Mirror", url: if is_movie { format!("https://aether.ist/media/tmdb-movie-{tmdb_id}") } else { format!("https://aether.ist/media/tmdb-tv-{tmdb_id}/{s}/{e}") } },
        EmbedServer { id: "vidnest", name: "Vidnest", tag: "Mirror", url: if is_movie { format!("https://vidnest.fun/movie/{tmdb_id}") } else { format!("https://vidnest.fun/tv/{tmdb_id}/{s}/{e}") } },
        EmbedServer { id: "frembed", name: "Frembed", tag: "FR/Multi", url: if is_movie { format!("https://frembed.uno/embed/movie/{tmdb_id}") } else { format!("https://frembed.uno/embed/serie/{tmdb_id}?sa={s}&epi={e}") } },
        EmbedServer { id: "scape", name: "Scape", tag: "Multi-Sub", url: if is_movie { format!("https://nxsha.screenscape.me/embed/movie/{tmdb_id}") } else { format!("https://nxsha.screenscape.me/embed/tv/{tmdb_id}/{s}/{e}") } },
        EmbedServer { id: "rive", name: "Rive", tag: "HD", url: if is_movie { format!("https://watch.rivestream.app/embed?type=movie&id={tmdb_id}") } else { format!("https://watch.rivestream.app/embed?type=tv&id={tmdb_id}&season={s}&episode={e}") } },
        EmbedServer { id: "peachify", name: "Peachify", tag: "Mirror", url: if is_movie { format!("https://peachify.top/embed/movie/{tmdb_id}") } else { format!("https://peachify.top/embed/tv/{tmdb_id}/{s}/{e}") } },
    ];

    if is_movie {
        list.push(EmbedServer {
            id: "kinohub",
            name: "KinoHub",
            tag: "Movie HD",
            url: format!("https://on.kinohub.vip/movie/{tmdb_id}"),
        });
    }

    if let Some(imdb) = imdb_id.filter(|v| v.starts_with("tt") && v.len() > 2) {
        list.push(EmbedServer {
            id: "devideosrc",
            name: "DeVideoSrc",
            tag: "IMDb",
            url: if is_movie {
                format!("https://devideosrc.co/custom/movie/{imdb}")
            } else {
                format!("https://devideosrc.co/custom/serial/{imdb}/{s}/{e}")
            },
        });
    }

    list
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    if req.method() == Method::Options {
        return Ok(Response::empty()?.with_status(204).with_headers(cors_headers(86400)));
    }

    let url = req.url()?;
    let path = url.path();

    // 1. Health check
    if path == "/" || path == "/api/health" {
        return json_with_cors(
            &json!({
                "ok": true,
                "service": "nasaflix-rust-worker",
                "runtime": "cloudflare-workers-wasm",
                "endpoints": [
                    "/api/health",
                    "/api/servers/:type/:tmdbId?s=1&e=1&imdb=tt...",
                    "/api/subtitles/:type/:imdbId?s=1&e=1&tmdb=...",
                    "/api/tmdb/:path"
                ]
            }),
            200,
            60,
        );
    }

    // 2. Dynamic servers endpoint: /api/servers/:type/:tmdbId
    if let Some(rest) = path.strip_prefix("/api/servers/") {
        let parts: Vec<&str> = rest.split('/').filter(|p| !p.is_empty()).collect();
        if parts.len() == 2 {
            let media_type = if parts[0] == "tv" { "tv" } else { "movie" };
            let tmdb_id: String = parts[1].chars().filter(|c| c.is_ascii_digit()).collect();
            if tmdb_id.is_empty() {
                return json_with_cors(&json!({ "error": "Invalid tmdbId" }), 400, 0);
            }
            let season = url
                .query_pairs()
                .find(|(k, _)| k == "s")
                .and_then(|(_, v)| v.parse::<u32>().ok())
                .unwrap_or(1);
            let episode = url
                .query_pairs()
                .find(|(k, _)| k == "e")
                .and_then(|(_, v)| v.parse::<u32>().ok())
                .unwrap_or(1);
            let imdb = url
                .query_pairs()
                .find(|(k, _)| k == "imdb")
                .map(|(_, v)| v.into_owned());

            let servers = build_servers(&tmdb_id, media_type, season, episode, imdb.as_deref());
            return json_with_cors(&json!({ "count": servers.len(), "servers": servers }), 200, 300);
        }
    }

    // 3. Aggregated subtitles endpoint: /api/subtitles/:type/:imdbId
    if let Some(rest) = path.strip_prefix("/api/subtitles/") {
        let parts: Vec<&str> = rest.split('/').filter(|p| !p.is_empty()).collect();
        if parts.len() == 2 {
            let is_tv = parts[0] == "tv";
            let imdb_id = parts[1];
            let season = url
                .query_pairs()
                .find(|(k, _)| k == "s")
                .and_then(|(_, v)| v.parse::<u32>().ok())
                .unwrap_or(1);
            let episode = url
                .query_pairs()
                .find(|(k, _)| k == "e")
                .and_then(|(_, v)| v.parse::<u32>().ok())
                .unwrap_or(1);
            let tmdb = url
                .query_pairs()
                .find(|(k, _)| k == "tmdb")
                .map(|(_, v)| v.into_owned());

            let os_url = if is_tv {
                format!("https://opensubtitles-v3.strem.io/subtitles/series/{imdb_id}:{season}:{episode}.json")
            } else {
                format!("https://opensubtitles-v3.strem.io/subtitles/movie/{imdb_id}.json")
            };

            let mut os_data = json!({ "subtitles": [] });
            if let Ok(mut resp) = Fetch::Url(Url::parse(&os_url)?).send().await {
                if let Ok(text) = resp.text().await {
                    if let Ok(parsed) = serde_json::from_str::<Value>(&text) {
                        os_data = parsed;
                    }
                }
            }

            let mut vdrk_data = json!([]);
            if let Some(tid) = tmdb.filter(|v| !v.is_empty()) {
                let vdrk_url = if is_tv {
                    format!("https://sub.vdrk.site/v2/tv/{tid}/{season}/{episode}")
                } else {
                    format!("https://sub.vdrk.site/v2/movie/{tid}")
                };
                if let Ok(u) = Url::parse(&vdrk_url) {
                    if let Ok(mut resp) = Fetch::Url(u).send().await {
                        if resp.status_code() == 200 {
                            if let Ok(text) = resp.text().await {
                                if let Ok(parsed) = serde_json::from_str::<Value>(&text) {
                                    vdrk_data = parsed;
                                }
                            }
                        }
                    }
                }
            }

            return json_with_cors(
                &json!({
                    "subtitles": os_data.get("subtitles").cloned().unwrap_or(json!([])),
                    "vdrk": vdrk_data
                }),
                200,
                600,
            );
        }
    }

    // 4. Cached TMDB proxy keeping TMDB_API_KEY secret: /api/tmdb/*
    if let Some(tmdb_path) = path.strip_prefix("/api/tmdb/") {
        let api_key = match env.secret("TMDB_API_KEY") {
            Ok(s) => s.to_string(),
            Err(_) => {
                return json_with_cors(
                    &json!({ "error": "TMDB_API_KEY secret is not configured" }),
                    500,
                    0,
                )
            }
        };

        let mut target = format!("https://api.themoviedb.org/3/{tmdb_path}?api_key={api_key}");
        for (k, v) in url.query_pairs() {
            if k != "api_key" {
                target.push('&');
                target.push_str(&format!("{k}={v}"));
            }
        }

        let mut upstream = Fetch::Url(Url::parse(&target)?).send().await?;
        let status = upstream.status_code();
        let body = upstream.text().await?;
        let mut resp = Response::ok(body)?.with_status(status);
        resp = resp.with_headers(cors_headers(300));
        let _ = resp.headers_mut().set("Content-Type", "application/json; charset=utf-8");
        return Ok(resp);
    }

    json_with_cors(&json!({ "error": "Not found" }), 404, 0)
}
