use super::helpers::*;
use super::*;

#[derive(Debug, Deserialize)]
#[serde(default)]
struct CloudCheckResponse {
    allowed: bool,
    matched: Vec<String>,
}

impl Default for CloudCheckResponse {
    fn default() -> Self {
        Self {
            allowed: true,
            matched: Vec::new(),
        }
    }
}

impl Service {
    /// Checks a candidate name against the local text/JSON word lists.
    pub(super) fn moderation_check(&self, params: &Value) -> Result<Value> {
        let name = params.get("name").map(as_string).unwrap_or_default();
        to_value(fg_auth::moderation::check(&self.root, name.trim())?)
    }

    /// Downloads a JSON word list and replaces the cloud cache under the data
    /// root. The local `sensitive_words.txt` file is left untouched and is
    /// still merged on every check.
    pub(super) async fn moderation_cloud_update(&self, params: &Value) -> Result<Value> {
        let raw_url = params
            .get("url")
            .map(as_string)
            .unwrap_or_default()
            .trim()
            .to_string();
        let url = fg_net::Url::parse(&raw_url).map_err(|error| {
            Error::with_detail(
                ErrorKind::InvalidInput,
                "error.moderation.url",
                error.to_string(),
            )
        })?;
        let response = self.http_client()?.get(&url).await?;
        if !response.status().is_success() {
            return Err(Error::with_detail(
                ErrorKind::Network,
                "error.moderation.response",
                format!("HTTP {}", response.status()),
            ));
        }
        let list = response
            .json::<fg_auth::moderation::CloudWordList>()
            .await
            .map_err(|error| {
                Error::with_detail(
                    ErrorKind::Parse,
                    "error.moderation.response",
                    error.to_string(),
                )
            })?;
        let version = list.version;
        let count = list.words.len();
        let updated_at = list.updated_at.clone();
        fg_auth::moderation::save_cloud_words(&self.root, &list)?;
        Ok(json!({
            "version": version,
            "count": count,
            "updatedAt": updated_at,
            "source": raw_url,
            "file": fg_auth::moderation::CLOUD_WORDS_FILE,
        }))
    }

    /// Checks a name against both the local list and an optional remote
    /// service. The remote call is `GET <url>?name=<urlencoded name>` and is
    /// combined with the local result.
    pub(super) async fn moderation_cloud_check(&self, params: &Value) -> Result<Value> {
        let raw_url = params
            .get("url")
            .map(as_string)
            .unwrap_or_default()
            .trim()
            .to_string();
        let name = params.get("name").map(as_string).unwrap_or_default();
        let name = name.trim();
        let mut url = fg_net::Url::parse(&raw_url).map_err(|error| {
            Error::with_detail(
                ErrorKind::InvalidInput,
                "error.moderation.url",
                error.to_string(),
            )
        })?;
        url.query_pairs_mut().append_pair("name", name);
        let response = self.http_client()?.get(&url).await?;
        if !response.status().is_success() {
            return Err(Error::with_detail(
                ErrorKind::Network,
                "error.moderation.response",
                format!("HTTP {}", response.status()),
            ));
        }
        let remote = response
            .json::<CloudCheckResponse>()
            .await
            .map_err(|error| {
                Error::with_detail(
                    ErrorKind::Parse,
                    "error.moderation.response",
                    error.to_string(),
                )
            })?;
        let local = fg_auth::moderation::check(&self.root, name)?;
        let mut matched = local.matched.clone();
        for word in remote.matched {
            if !matched
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(&word))
            {
                matched.push(word);
            }
        }
        Ok(json!({
            "allowed": local.allowed && remote.allowed,
            "matched": matched,
            "files": local.files,
            "wordCount": local.word_count,
            "localAllowed": local.allowed,
            "cloudAllowed": remote.allowed,
        }))
    }
}
