//! Loopback JSON API client. The window keeps the same contract the old webview used; only the
//! transport changed (no IPC bridge), so every call stays a plain HTTP request.

use anyhow::{anyhow, Result};
use qd_daemon::{ApprovalView, PeerView, TransferView};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use std::future::Future;
use std::net::SocketAddr;
use std::time::Duration;

#[derive(Clone)]
pub struct Rpc {
    http: reqwest::Client,
    base: String,
    token: String,
    runtime: tokio::runtime::Handle,
}

impl Rpc {
    pub fn new(addr: SocketAddr, token: &str, runtime: tokio::runtime::Handle) -> Self {
        Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(15))
                .build()
                .unwrap_or_default(),
            base: format!("http://{addr}"),
            token: token.to_string(),
            runtime,
        }
    }

    /// Hyper needs a Tokio reactor, and the window runs on GPUI's executor; every request is
    /// polled on the daemon runtime instead.
    async fn on_runtime<T: Send + 'static>(
        &self,
        request: impl Future<Output = Result<T>> + Send + 'static,
    ) -> Result<T> {
        match self.runtime.spawn(request).await {
            Ok(result) => result,
            Err(error) => Err(anyhow!("daemon runtime stopped: {error}")),
        }
    }

    async fn request(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<Value> {
        let url = format!("{}{path}", self.base);
        let mut request = self.http.request(method, url).bearer_auth(&self.token);
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().await.map_err(|e| anyhow!("{e}"))?;
        let status = response.status();
        let text = response.text().await.map_err(|e| anyhow!("{e}"))?;
        let value: Value = if text.trim().is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&text).unwrap_or_else(|_| json!({ "error": text }))
        };
        if status.is_success() {
            Ok(value)
        } else {
            Err(anyhow!(
                "{}",
                value
                    .get("error")
                    .and_then(Value::as_str)
                    .unwrap_or("request failed")
            ))
        }
    }

    async fn typed<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let value = self.request(reqwest::Method::GET, path, None).await?;
        serde_json::from_value(value).map_err(|e| anyhow!("{e}"))
    }

    pub async fn status(&self) -> Result<crate::model::Status> {
        let rpc = self.clone();
        self.on_runtime(async move { rpc.typed("/api/status").await })
            .await
    }

    pub async fn peers(&self) -> Result<Vec<PeerView>> {
        let rpc = self.clone();
        self.on_runtime(async move { rpc.typed("/api/peers").await })
            .await
    }

    pub async fn transfers(&self) -> Result<Vec<TransferView>> {
        let rpc = self.clone();
        self.on_runtime(async move { rpc.typed("/api/transfers?limit=50").await })
            .await
    }

    pub async fn trust(&self) -> Result<Vec<crate::model::TrustedPeer>> {
        let rpc = self.clone();
        self.on_runtime(async move { rpc.typed("/api/trust").await })
            .await
    }

    pub async fn config(&self) -> Result<crate::model::ConfigView> {
        let rpc = self.clone();
        self.on_runtime(async move { rpc.typed("/api/config").await })
            .await
    }

    pub async fn approvals(&self) -> Result<Vec<ApprovalView>> {
        let rpc = self.clone();
        self.on_runtime(async move { rpc.typed("/api/approvals").await })
            .await
    }

    pub async fn send(&self, body: Value) -> Result<Value> {
        let rpc = self.clone();
        self.on_runtime(async move {
            rpc.request(reqwest::Method::POST, "/api/send", Some(body))
                .await
        })
        .await
    }

    pub async fn cancel(&self, id: &str) -> Result<Value> {
        let path = format!("/api/transfers/{}/cancel", urlencode(id));
        let rpc = self.clone();
        self.on_runtime(async move { rpc.request(reqwest::Method::POST, &path, None).await })
            .await
    }

    pub async fn clear_transfers(&self) -> Result<Value> {
        let rpc = self.clone();
        self.on_runtime(async move {
            rpc.request(reqwest::Method::POST, "/api/transfers/clear", None)
                .await
        })
        .await
    }

    pub async fn respond_approval(&self, id: &str, accept: bool, remember: bool) -> Result<Value> {
        let path = format!("/api/approvals/{}", urlencode(id));
        let rpc = self.clone();
        self.on_runtime(async move {
            rpc.request(
                reqwest::Method::POST,
                &path,
                Some(json!({ "accept": accept, "remember": remember })),
            )
            .await
        })
        .await
    }

    pub async fn forget(&self, device_id: &str) -> Result<Value> {
        let id: String = device_id.chars().take(16).collect();
        let path = format!("/api/trust/{}", urlencode(&id));
        let rpc = self.clone();
        self.on_runtime(async move { rpc.request(reqwest::Method::DELETE, &path, None).await })
            .await
    }

    pub async fn probe(&self, addr: &str, device_id: Option<&str>) -> Result<Value> {
        let mut body = json!({ "addr": addr });
        if let Some(device_id) = device_id.filter(|id| !id.is_empty()) {
            body["device_id"] = json!(device_id);
        }
        let rpc = self.clone();
        self.on_runtime(async move {
            rpc.request(reqwest::Method::POST, "/api/probe", Some(body))
                .await
        })
        .await
    }

    pub async fn patch_config(&self, body: Value) -> Result<crate::model::ConfigPatchReply> {
        let rpc = self.clone();
        self.on_runtime(async move {
            let value = rpc
                .request(reqwest::Method::PATCH, "/api/config", Some(body))
                .await?;
            serde_json::from_value(value).map_err(|e| anyhow!("{e}"))
        })
        .await
    }
}

fn urlencode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}
