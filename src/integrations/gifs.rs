use std::collections::HashMap;

use crate::error::Result;
use crate::shared::validation::validate_public_url;

const OTAKU_BASE: &str = "https://api.otakugifs.xyz/gif";
const NEKOS_BASE: &str = "https://nekos.best/api/v2";
const WAIFU_BASE: &str = "https://api.waifu.pics/sfw";

fn otaku_endpoint(category: &str) -> Option<&'static str> {
    Some(match category {
        "hug" => "hug",
        "pat" => "pat",
        "slap" => "slap",
        "poke" => "poke",
        "cuddle" => "cuddle",
        "kiss" => "kiss",
        "tickle" => "tickle",
        "highfive" => "highfive",
        "punch" => "punch",
        "bite" => "bite",
        "lick" => "lick",
        "dance" => "dance",
        "feed" => "feed",
        "smack" => "smack",
        "smile" => "smile",
        "blush" => "blush",
        "cry" => "cry",
        "wave" => "wave",
        "wink" => "wink",
        "handhold" => "handhold",
        "happy" => "happy",
        "thumbsup" => "thumbsup",
        "laugh" => "laugh",
        "stare" => "stare",
        "confused" => "confused",
        "smug" => "smug",
        "celebrate" => "celebrate",
        "angrystare" => "angrystare",
        "love" => "love",
        _ => return None,
    })
}

fn nekos_endpoint(category: &str) -> Option<&'static str> {
    otaku_endpoint(category)
}

fn waifu_endpoint(category: &str) -> Option<&'static str> {
    Some(match category {
        "cringe" => "cringe",
        "bonk" => "bonk",
        "yeet" => "yeet",
        "glomp" => "glomp",
        "kill" => "kill",
        "awoo" => "awoo",
        _ => return None,
    })
}

fn fallback_gif(category: &str) -> &'static str {
    match category {
        "pat" => "https://media1.tenor.com/m/B7jGkUT2MAIAAAAC/anime-head-pat.gif",
        "slap" => "https://media1.tenor.com/m/mIPhFV8FQ2cAAAAC/anime-slap.gif",
        "poke" => "https://media1.tenor.com/m/XYCVbaHEH1oAAAAC/anime-poke.gif",
        "cuddle" => "https://media1.tenor.com/m/fv2pmatMxbIAAAAC/anime-cuddle.gif",
        "kiss" => "https://media1.tenor.com/m/gUiu1zyxfzYAAAAC/anime-kiss.gif",
        "tickle" => "https://media1.tenor.com/m/7vvC4W39a_QAAAAC/anime-tickle.gif",
        "highfive" => "https://media1.tenor.com/m/HF5GQYH1bHUAAAAC/anime-high-five.gif",
        "punch" => "https://media1.tenor.com/m/P6ScMJgKfnwAAAAC/anime-punch.gif",
        "bite" => "https://media1.tenor.com/m/FBu_lGKJ-p0AAAAC/anime-bite.gif",
        "lick" => "https://media1.tenor.com/m/Yq8l1c0XdZcAAAAC/anime-lick.gif",
        "dance" => "https://media1.tenor.com/m/wU1MJtxLKp8AAAAC/anime-dance.gif",
        "smile" => "https://media1.tenor.com/m/sm8U0JFAY0AAAAAC/anime-smile.gif",
        "cry" => "https://media1.tenor.com/m/FNaQI4l18j4AAAAC/anime-cry.gif",
        "wave" => "https://media1.tenor.com/m/FILpB3j7jNsAAAAC/anime-wave.gif",
        "wink" => "https://media1.tenor.com/m/5R2v5EH-xpAAAAAC/anime-wink.gif",
        "handhold" => "https://media1.tenor.com/m/XB3uNV_HLwcAAAAC/anime-holding-hands.gif",
        "feed" => "https://media1.tenor.com/m/kXE8rG3eN2YAAAAC/anime-feeding.gif",
        "spank" | "smack" => "https://media1.tenor.com/m/S9Z1VN7gXNwAAAAC/anime-spank.gif",
        _ => "https://media1.tenor.com/m/hTV82mal-eAAAAAC/anime-hug.gif",
    }
}

fn normalize(category: &str) -> &str {
    match category {
        "brofist" => "highfive",
        "nom" => "feed",
        "spank" => "smack",
        other => other,
    }
}

#[derive(Clone)]
pub struct GifService {
    client: reqwest::Client,
}

impl GifService {
    pub fn new(client: reqwest::Client) -> Self {
        Self { client }
    }

    pub async fn get(&self, category: &str) -> Result<String> {
        let lowered = category.to_lowercase();
        let key = normalize(&lowered);

        if let Some(endpoint) = otaku_endpoint(key) {
            if let Some(url) = self.fetch_otaku(endpoint).await {
                return Ok(url);
            }
        }
        if let Some(endpoint) = nekos_endpoint(key) {
            if let Some(url) = self.fetch_nekos(endpoint).await {
                return Ok(url);
            }
        }
        if let Some(endpoint) = waifu_endpoint(key) {
            if let Some(url) = self.fetch_waifu(endpoint).await {
                return Ok(url);
            }
        }
        Ok(fallback_gif(key).to_string())
    }

    async fn fetch_otaku(&self, reaction: &str) -> Option<String> {
        let response = self
            .client
            .get(OTAKU_BASE)
            .query(&[("reaction", reaction), ("format", "gif")])
            .send()
            .await
            .ok()?;
        if !response.status().is_success() {
            return None;
        }
        let payload: HashMap<String, serde_json::Value> = response.json().await.ok()?;
        payload
            .get("url")
            .and_then(|v| v.as_str())
            .filter(|url| validate_public_url(url).is_ok())
            .map(str::to_string)
    }

    async fn fetch_nekos(&self, category: &str) -> Option<String> {
        let response = self
            .client
            .get(format!("{NEKOS_BASE}/{category}"))
            .query(&[("amount", "5")])
            .send()
            .await
            .ok()?;
        if !response.status().is_success() {
            return None;
        }
        let payload: serde_json::Value = response.json().await.ok()?;
        let items = payload.get("results")?.as_array()?;
        let urls: Vec<&str> = items
            .iter()
            .filter_map(|item| item.get("url").and_then(|v| v.as_str()))
            .filter(|url| validate_public_url(url).is_ok())
            .collect();
        urls.get(rand_index(urls.len())).map(|s| s.to_string())
    }

    async fn fetch_waifu(&self, reaction: &str) -> Option<String> {
        let response = self
            .client
            .get(format!("{WAIFU_BASE}/{reaction}"))
            .send()
            .await
            .ok()?;
        if !response.status().is_success() {
            return None;
        }
        let payload: serde_json::Value = response.json().await.ok()?;
        payload
            .get("url")
            .and_then(|v| v.as_str())
            .filter(|url| url.ends_with(".gif") && validate_public_url(url).is_ok())
            .map(str::to_string)
    }
}

fn rand_index(len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    (uuid::Uuid::new_v4().as_u128() % len as u128) as usize
}

pub async fn fetch_gif(client: &reqwest::Client, category: &str) -> Result<String> {
    GifService::new(client.clone()).get(category).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_is_always_available() {
        assert!(fallback_gif("unknown").starts_with("https://"));
    }

    #[test]
    fn aliases_resolve_to_supported_categories() {
        assert_eq!(normalize("nom"), "feed");
        assert_eq!(normalize("spank"), "smack");
        assert!(otaku_endpoint(normalize("nom")).is_some());
        assert!(otaku_endpoint(normalize("spank")).is_some());
        assert!(fallback_gif(normalize("spank")).starts_with("https://"));
    }

    #[tokio::test]
    async fn unknown_category_returns_fallback_without_network() {
        // Unknown categories do not hit any provider.
        let service = GifService::new(reqwest::Client::new());
        let url = service.get("not_a_real_category").await.unwrap();
        assert!(url.starts_with("https://"));
    }
}
