use serde_json::Value;
use worker::*;

use crate::{
    model::{DataStatus, ProfileData},
    svg, ui,
};

const USER: &str = "iwasraisedonedm";

#[event(fetch)]
async fn fetch(req: Request, _env: Env, _ctx: Context) -> Result<Response> {
    if req.method() != Method::Get {
        return Response::error("Method not allowed", 405);
    }
    if req.path() != "/tui.svg" && req.path() != "/" {
        return Response::error("Not found", 404);
    }

    let profile = match load_profile().await {
        Ok(profile) => profile,
        Err(error) => {
            console_error!("Could not load public GitHub profile data: {error}");
            ProfileData::fallback()
        }
    };
    let mobile = req
        .url()?
        .query_pairs()
        .any(|(key, value)| key == "layout" && value == "mobile");
    let layout = if mobile {
        ui::draw_mobile(&profile)
    } else {
        ui::draw(&profile)
    };
    let image = svg::render(&layout);
    svg_response(image)
}

async fn load_profile() -> Result<ProfileData> {
    let user = get_json(&format!("https://api.github.com/users/{USER}")).await?;
    Ok(ProfileData {
        login: string(&user, "login").unwrap_or_else(|| USER.into()),
        followers: number(&user, "followers").unwrap_or_default(),
        public_repos: number(&user, "public_repos").unwrap_or_default(),
        source_status: DataStatus::Live,
    })
}

async fn get_json(url: &str) -> Result<Value> {
    let cache = Cache::default();
    if let Some(mut response) = cache.get(url, false).await? {
        return response.json().await;
    }

    let url = Url::parse(url)?;
    let headers = Headers::new();
    headers.set("Accept", "application/vnd.github+json")?;
    headers.set("User-Agent", "iwasraisedonedm-profile-tui")?;
    let mut init = RequestInit::new();
    init.with_headers(headers);
    let request = Request::new_with_init(url.as_str(), &init)?;
    let mut response = Fetch::Request(request).send().await?;
    if response.status_code() != 200 {
        return Err(Error::RustError(format!(
            "GitHub returned {}",
            response.status_code()
        )));
    }
    let body = response.text().await?;
    let parsed: Value =
        serde_json::from_str(&body).map_err(|err| Error::RustError(err.to_string()))?;
    let cached_headers = Headers::new();
    cached_headers.set("Content-Type", "application/json; charset=utf-8")?;
    cached_headers.set("Cache-Control", "public, max-age=300, s-maxage=300")?;
    let _ = cache
        .put(
            url.as_str(),
            Response::ok(body)?.with_headers(cached_headers),
        )
        .await;
    Ok(parsed)
}

fn svg_response(image: String) -> Result<Response> {
    let headers = Headers::new();
    headers.set("Content-Type", "image/svg+xml; charset=utf-8")?;
    headers.set(
        "Cache-Control",
        "public, max-age=300, s-maxage=300, stale-while-revalidate=60",
    )?;
    headers.set("X-Content-Type-Options", "nosniff")?;
    Ok(Response::ok(image)?.with_headers(headers))
}

fn string(value: &Value, key: &str) -> Option<String> {
    value.get(key)?.as_str().map(str::to_owned)
}

fn number(value: &Value, key: &str) -> Option<u64> {
    value.get(key)?.as_u64()
}
