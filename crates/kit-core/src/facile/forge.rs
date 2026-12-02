use std::sync::OnceLock;
use std::time::Duration;

use super::net::{Net, UreqNet};
use super::FacileError;
use crate::forge::FORGE_URL;

const DOWNLOAD_ATTEMPTS: u32 = 3;

type TokenSource = Box<dyn Fn() -> String + Send + Sync>;

/// Releases on the Facile forge: downloads from the web host, release lists from its API.
pub struct Forge {
    /// The forge, `https://forge.facile.studio` outside tests. The API lives under `/api/v1`.
    pub web: String,
    /// The pause before the first retry; each later retry waits one more step.
    pub retry_delay: Duration,
    /// The network.
    pub net: Box<dyn Net>,
    token_source: TokenSource,
    token: OnceLock<String>,
}

impl Default for Forge {
    fn default() -> Self {
        Forge::new(Box::new(UreqNet::default()), Box::new(token_from_env))
    }
}

impl Forge {
    /// A client on the real forge with the given network and token source.
    pub fn new(net: Box<dyn Net>, token_source: TokenSource) -> Forge {
        Forge {
            web: FORGE_URL.to_string(),
            retry_delay: Duration::from_secs(1),
            net,
            token_source,
            token: OnceLock::new(),
        }
    }

    /// Headers for an API call. The token goes to API calls only, never to a download.
    pub fn api_headers(&self) -> Vec<(&'static str, String)> {
        let mut headers = vec![("Accept", "application/json".to_string())];
        let token = self.token.get_or_init(|| (self.token_source)());
        if !token.is_empty() {
            headers.push(("Authorization", format!("token {token}")));
        }
        headers
    }

    /// Downloads one release file. A server error is retried twice; anything else fails at once.
    pub fn release_asset(&self, repo: &str, tag: &str, name: &str) -> Result<Vec<u8>, FacileError> {
        let url = format!("{}/{repo}/releases/download/{tag}/{name}", self.web);
        let mut last = None;
        for attempt in 0..DOWNLOAD_ATTEMPTS {
            match self.net.get(&url, &[]) {
                Ok(blob) => return Ok(blob),
                Err(e) if e.code().is_some_and(|c| c >= 500) => last = Some(e),
                Err(e) => return Err(e.into()),
            }
            std::thread::sleep(self.retry_delay * (attempt + 1));
        }
        Err(FacileError::Download(
            last.map(|e| e.to_string()).unwrap_or_default(),
        ))
    }
}

/// The forge token from `KIT_FORGE_TOKEN`, then `FORGE_TOKEN`. Empty when none is set: public repos need none.
pub fn token_from_env() -> String {
    ["KIT_FORGE_TOKEN", "FORGE_TOKEN"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .map(|token| token.trim().to_string())
        .find(|token| !token.is_empty())
        .unwrap_or_default()
}
