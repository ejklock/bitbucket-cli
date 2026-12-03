use anyhow::{Context, Result};
use reqwest::{Client, Response, StatusCode};
use serde::de::DeserializeOwned;

use crate::auth::{AuthManager, Credential, OAuthFlow};
use crate::models::Paginated;

const API_BASE_URL: &str = "https://api.bitbucket.org/2.0";

/// User-Agent header sent with every request, versioned from Cargo metadata.
pub(crate) const USER_AGENT: &str = concat!("bitbucket-cli/", env!("CARGO_PKG_VERSION"));

/// Bitbucket API client
#[derive(Clone)]
pub struct BitbucketClient {
    client: Client,
    credential: Credential,
    base_url: String,
}

impl BitbucketClient {
    /// Create a new authenticated client
    pub fn new(credential: Credential) -> Result<Self> {
        Self::with_base_url(credential, API_BASE_URL)
    }

    /// Create a client that talks to `base_url` instead of the Bitbucket API.
    pub(crate) fn with_base_url(credential: Credential, base_url: &str) -> Result<Self> {
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .timeout(std::time::Duration::from_secs(30))
            .connect_timeout(std::time::Duration::from_secs(10))
            .build()
            .context("Failed to create HTTP client")?;

        Ok(Self {
            client,
            credential,
            base_url: base_url.to_string(),
        })
    }

    /// Create a client from stored credentials, automatically refreshing if needed
    pub async fn from_stored() -> Result<Self> {
        Self::from_auth_manager(&AuthManager::new()?).await
    }

    /// Create a client from the credential `auth_manager` selects,
    /// automatically refreshing if needed
    pub async fn from_auth_manager(auth_manager: &AuthManager) -> Result<Self> {
        let credential = auth_manager
            .get_credentials()?
            .context("Not authenticated. Run 'bitbucket auth login' first.")?;

        // Auto-refresh if the token is expiring soon and we have everything needed
        let credential = if credential.needs_refresh() {
            if let (
                Credential::OAuth {
                    refresh_token: Some(refresh_token),
                    ..
                },
                Some((client_id, client_secret)),
            ) = (&credential, credential.oauth_consumer_credentials())
            {
                let flow = OAuthFlow::new(client_id.to_string(), client_secret.to_string());
                match flow.refresh_token(auth_manager, refresh_token).await {
                    Ok(refreshed) => refreshed,
                    Err(e) => {
                        eprintln!("Warning: token refresh failed: {}", e);
                        credential // Fall back to existing credential if refresh fails
                    }
                }
            } else {
                credential
            }
        } else {
            credential
        };

        Self::new(credential)
    }

    /// Build a URL for an API endpoint
    pub fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    /// Make a GET request
    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let response = self
            .client
            .get(self.url(path))
            .header("Authorization", self.credential.auth_header())
            .send()
            .await
            .context("Request failed")?;

        self.handle_response(response).await
    }

    /// Make a GET request with query parameters
    pub async fn get_with_query<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<T> {
        let response = self
            .client
            .get(self.url(path))
            .header("Authorization", self.credential.auth_header())
            .query(query)
            .send()
            .await
            .context("Request failed")?;

        self.handle_response(response).await
    }

    /// Make a GET request to an absolute URL (e.g. a pagination `next` link)
    pub(crate) async fn get_absolute<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        let response = self
            .client
            .get(url)
            .header("Authorization", self.credential.auth_header())
            .send()
            .await
            .context("Request failed")?;

        self.handle_response(response).await
    }

    /// Make a GET request that returns the raw response body as text
    pub(crate) async fn get_text(&self, path: &str, accept: Option<&str>) -> Result<String> {
        let mut request = self
            .client
            .get(self.url(path))
            .header("Authorization", self.credential.auth_header());

        if let Some(accept) = accept {
            request = request.header("Accept", accept);
        }

        let response = request.send().await.context("Request failed")?;
        let status = response.status();

        if status.is_success() {
            response
                .text()
                .await
                .context("Failed to read response body")
        } else {
            self.handle_error(status, response).await
        }
    }

    /// Make a GET request that returns the raw response body as bytes
    pub(crate) async fn get_bytes(&self, path: &str) -> Result<bytes::Bytes> {
        let response = self
            .client
            .get(self.url(path))
            .header("Authorization", self.credential.auth_header())
            .send()
            .await
            .context("Request failed")?;

        let status = response.status();

        if status.is_success() {
            response
                .bytes()
                .await
                .context("Failed to read response body")
        } else {
            self.handle_error(status, response).await
        }
    }

    /// Make a POST request with JSON body
    pub async fn post<T: DeserializeOwned, B: serde::Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        let response = self
            .client
            .post(self.url(path))
            .header("Authorization", self.credential.auth_header())
            .json(body)
            .send()
            .await
            .context("Request failed")?;

        self.handle_response(response).await
    }

    /// Make a POST request without expecting a response body
    pub async fn post_no_response<B: serde::Serialize>(&self, path: &str, body: &B) -> Result<()> {
        let response = self
            .client
            .post(self.url(path))
            .header("Authorization", self.credential.auth_header())
            .json(body)
            .send()
            .await
            .context("Request failed")?;

        self.handle_empty_response(response).await
    }

    /// Make a multipart/form-data POST request, not expecting a JSON response body.
    ///
    /// Used for endpoints like repository downloads, which accept file uploads and
    /// respond with `201 Created` and an empty body.
    pub async fn post_multipart(&self, path: &str, form: reqwest::multipart::Form) -> Result<()> {
        let response = self
            .client
            .post(self.url(path))
            .header("Authorization", self.credential.auth_header())
            .multipart(form)
            // Uploads carry arbitrarily large bodies; the client-wide 30s
            // timeout is tuned for JSON calls and would doom large transfers,
            // so override it per-request (connect_timeout still applies).
            .timeout(std::time::Duration::from_secs(900))
            .send()
            .await
            .context("Request failed")?;

        self.handle_empty_response(response).await
    }

    /// Make a PUT request with JSON body
    pub async fn put<T: DeserializeOwned, B: serde::Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        let response = self
            .client
            .put(self.url(path))
            .header("Authorization", self.credential.auth_header())
            .json(body)
            .send()
            .await
            .context("Request failed")?;

        self.handle_response(response).await
    }

    /// Make a DELETE request
    pub async fn delete(&self, path: &str) -> Result<()> {
        let response = self
            .client
            .delete(self.url(path))
            .header("Authorization", self.credential.auth_header())
            .send()
            .await
            .context("Request failed")?;

        self.handle_empty_response(response).await
    }

    /// Fetch one page of a paginated endpoint: the page `cursor` names when
    /// given (it replaces `query`), else the first page of `query`.
    pub(crate) async fn get_page<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
        cursor: Option<&str>,
    ) -> Result<Paginated<T>> {
        match cursor {
            Some(cursor) => {
                let url = cursor_url(&self.base_url, path, cursor)?;
                self.get_absolute(&url).await
            }
            None => self.get_with_query(path, query).await,
        }
    }

    /// One page of a listing: `params` are its query parameters, an absent
    /// value left out; `cursor` replaces them as in [`Self::get_page`].
    pub(crate) async fn get_listing<T: DeserializeOwned>(
        &self,
        path: &str,
        params: &[(&str, Option<String>)],
        cursor: Option<&str>,
    ) -> Result<Paginated<T>> {
        let query: Vec<(&str, &str)> = params
            .iter()
            .filter_map(|(key, value)| value.as_deref().map(|value| (*key, value)))
            .collect();
        self.get_page(path, &query, cursor).await
    }

    /// Fetch all pages of a paginated endpoint
    pub async fn get_all_pages<T: DeserializeOwned>(&self, path: &str) -> Result<Vec<T>> {
        let mut all_items = Vec::new();
        let mut next_url: Option<String> = Some(self.url(path));

        while let Some(url) = next_url {
            let response = self
                .client
                .get(&url)
                .header("Authorization", self.credential.auth_header())
                .send()
                .await
                .context("Request failed")?;

            let page: Paginated<T> = self.handle_response(response).await?;
            all_items.extend(page.values);
            next_url = page.next;
        }

        Ok(all_items)
    }

    /// Handle API response
    async fn handle_response<T: DeserializeOwned>(&self, response: Response) -> Result<T> {
        let status = response.status();

        if status.is_success() {
            response
                .json()
                .await
                .context("Failed to parse response JSON")
        } else {
            self.handle_error(status, response).await
        }
    }

    /// Handle empty response (for DELETE, etc.)
    async fn handle_empty_response(&self, response: Response) -> Result<()> {
        let status = response.status();

        if status.is_success() {
            Ok(())
        } else {
            self.handle_error(status, response).await
        }
    }

    /// Handle API errors
    async fn handle_error<T>(&self, status: StatusCode, response: Response) -> Result<T> {
        let body = response.text().await.unwrap_or_default();

        match status {
            StatusCode::UNAUTHORIZED => {
                anyhow::bail!("Authentication failed. Try running 'bitbucket auth login' again.")
            }
            StatusCode::FORBIDDEN => {
                anyhow::bail!("Access denied. You don't have permission to access this resource.")
            }
            StatusCode::NOT_FOUND => {
                anyhow::bail!("Resource not found.")
            }
            StatusCode::TOO_MANY_REQUESTS => {
                anyhow::bail!("Rate limit exceeded. Please wait and try again.")
            }
            _ => {
                // Try to parse error message from response
                if let Ok(error) = serde_json::from_str::<ApiError>(&body) {
                    if let Some(msg) = error.error.message {
                        anyhow::bail!("API error: {}", msg);
                    }
                }
                anyhow::bail!("API error ({}): {}", status, body)
            }
        }
    }
}

/// The URL of the page a cursor names: the cursor is the query string of a
/// previous page's `next` link, always appended to the listing's own path on
/// the API base, so it cannot send the credential anywhere else.
pub(crate) fn cursor_url(base_url: &str, path: &str, cursor: &str) -> Result<String> {
    let cursor = cursor.strip_prefix('?').unwrap_or(cursor);
    if cursor.is_empty()
        || cursor
            .chars()
            .any(|c| c == '#' || c.is_whitespace() || c.is_control())
    {
        anyhow::bail!(
            "invalid --cursor {cursor:?}: pass the next_cursor of a previous page unchanged"
        );
    }
    Ok(format!("{base_url}{path}?{cursor}"))
}

#[derive(serde::Deserialize)]
struct ApiError {
    error: ApiErrorDetail,
}

#[derive(serde::Deserialize)]
struct ApiErrorDetail {
    message: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::{BitbucketClient, cursor_url};
    use crate::auth::Credential;
    use crate::models::Paginated;
    use wiremock::matchers::{method, path, query_param, query_param_is_missing};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const BASE: &str = "https://api.bitbucket.org/2.0";
    const ACTIVITY: &str = "/repositories/a/b/pullrequests/1/activity";

    #[test]
    fn cursor_url_appends_the_cursor_to_the_listing_path() {
        assert_eq!(
            cursor_url(BASE, ACTIVITY, "ctx=abc&pagelen=25").unwrap(),
            format!("{BASE}{ACTIVITY}?ctx=abc&pagelen=25")
        );
        assert_eq!(
            cursor_url(BASE, ACTIVITY, "?page=2").unwrap(),
            format!("{BASE}{ACTIVITY}?page=2")
        );
    }

    #[test]
    fn cursor_url_rejects_what_is_not_a_bare_query_string() {
        for cursor in ["", "?", "page=2#x", "page=2 x", "page=2\nx", "a=1\tb"] {
            assert!(cursor_url(BASE, ACTIVITY, cursor).is_err(), "{cursor:?}");
        }
    }

    fn client_for(server: &MockServer) -> BitbucketClient {
        let credential = Credential::ApiKey {
            username: "user".to_string(),
            api_key: "key".to_string(),
        };
        BitbucketClient::with_base_url(credential, &server.uri()).unwrap()
    }

    #[tokio::test]
    async fn get_page_with_a_cursor_sends_only_the_cursor_query() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(ACTIVITY))
            .and(query_param("ctx", "abc"))
            .and(query_param_is_missing("sort"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "values": [7], "next": null
            })))
            .expect(1)
            .mount(&server)
            .await;

        let page: Paginated<u32> = client_for(&server)
            .get_page(ACTIVITY, &[("sort", "-created_on")], Some("ctx=abc"))
            .await
            .unwrap();
        assert_eq!(page.values, vec![7]);
    }

    #[tokio::test]
    async fn get_page_without_a_cursor_sends_the_query() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(ACTIVITY))
            .and(query_param("sort", "-created_on"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "values": [1, 2]
            })))
            .expect(1)
            .mount(&server)
            .await;

        let page: Paginated<u32> = client_for(&server)
            .get_page(ACTIVITY, &[("sort", "-created_on")], None)
            .await
            .unwrap();
        assert_eq!(page.values, vec![1, 2]);
    }
}
