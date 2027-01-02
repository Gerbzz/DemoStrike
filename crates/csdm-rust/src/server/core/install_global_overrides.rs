// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/install-global-overrides.ts

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};

use super::types::ServerError;

/// Minimal HTTP request model passed through the global fetch override wrapper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    pub url: String,
    pub method: String,
    pub headers: BTreeMap<String, String>,
    pub body: Option<Vec<u8>>,
}

impl HttpRequest {
    pub fn get(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            method: "GET".to_owned(),
            headers: BTreeMap::new(),
            body: None,
        }
    }

    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.insert(name.into(), value.into());
        self
    }
}

/// Minimal HTTP response model returned by a `FetchClient`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

/// Transport/client error kinds corresponding to Fetch API exceptions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchClientError {
    /// Mirrors Fetch API `TypeError` raised on network/connectivity failures.
    NetworkTypeError(String),
    /// Any non-network error that should propagate unchanged.
    Other(String),
}

/// Abstraction over the underlying HTTP fetch implementation.
pub trait FetchClient: Send + Sync {
    fn fetch(&self, request: HttpRequest) -> Result<HttpResponse, FetchClientError>;
}

/// Wraps a `FetchClient` with the exact behavior of `install-global-overrides.ts`:
/// - In dev mode (`is_dev == true`), preserves request headers and sets `accept-encoding: identity`
///   so bodies remain readable in network inspection tools.
/// - Translates Fetch API network `TypeError` failures into `ServerError::Network`.
pub struct GlobalFetchOverride<C: FetchClient> {
    inner: C,
    is_dev: bool,
}

impl<C: FetchClient> GlobalFetchOverride<C> {
    pub fn new(inner: C, is_dev: bool) -> Self {
        Self { inner, is_dev }
    }

    pub fn is_dev(&self) -> bool {
        self.is_dev
    }

    /// Merges base request headers with optional override headers and applies dev-mode
    /// `accept-encoding: identity` without losing existing headers.
    pub fn prepare_request(
        &self,
        mut request: HttpRequest,
        init_headers: Option<&BTreeMap<String, String>>,
    ) -> HttpRequest {
        if let Some(extra) = init_headers {
            for (name, value) in extra {
                set_header_case_insensitive(&mut request.headers, name, value);
            }
        }

        if self.is_dev {
            set_header_case_insensitive(&mut request.headers, "accept-encoding", "identity");
        }

        request
    }

    pub fn fetch(
        &self,
        request: HttpRequest,
        init_headers: Option<&BTreeMap<String, String>>,
    ) -> Result<HttpResponse, ServerError> {
        let prepared = self.prepare_request(request, init_headers);
        match self.inner.fetch(prepared) {
            Ok(response) => Ok(response),
            Err(FetchClientError::NetworkTypeError(detail)) => Err(ServerError::Network(detail)),
            Err(FetchClientError::Other(detail)) => Err(ServerError::Unknown(detail)),
        }
    }
}

fn set_header_case_insensitive(
    headers: &mut BTreeMap<String, String>,
    name: &str,
    value: &str,
) {
    let existing_keys: Vec<String> = headers
        .keys()
        .filter(|k| k.eq_ignore_ascii_case(name))
        .cloned()
        .collect();
    for key in existing_keys {
        headers.remove(&key);
    }
    headers.insert(name.to_ascii_lowercase(), value.to_owned());
}

static GLOBAL_OVERRIDES_INSTALLED: AtomicBool = AtomicBool::new(false);
static GLOBAL_OVERRIDES_DEV_MODE: AtomicBool = AtomicBool::new(false);

/// Marks global fetch overrides as installed for the current daemon lifecycle.
pub fn install_global_overrides(is_dev: bool) {
    GLOBAL_OVERRIDES_DEV_MODE.store(is_dev, Ordering::SeqCst);
    GLOBAL_OVERRIDES_INSTALLED.store(true, Ordering::SeqCst);
}

pub fn is_global_overrides_installed() -> bool {
    GLOBAL_OVERRIDES_INSTALLED.load(Ordering::SeqCst)
}

pub fn is_global_overrides_dev_mode() -> bool {
    GLOBAL_OVERRIDES_DEV_MODE.load(Ordering::SeqCst)
}
