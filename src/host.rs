use gateway_plugin_sdk::{


    client::{HostClient, SessionError},
    ErrorCode, PluginFault,
};
use serde::{de::DeserializeOwned, Serialize};

fn invalid() -> PluginFault {
    PluginFault::new(ErrorCode::InvalidInput, "invalid host callback payload")
}

/// 请求与响应都在二进制载荷里（`host.auth.*` 的约定）。
pub(crate) async fn payload_call<I: Serialize, O: DeserializeOwned>(
    host: &HostClient,
    method: &str,
    request: &I,
) -> Result<O, PluginFault> {
    let reply = host
        .call(
            method,
            serde_json::json!({}),
            serde_json::to_vec(request).map_err(|_| invalid())?,
        )
        .await
        .map_err(SessionError::into_plugin_fault)?;
    if reply.result != serde_json::json!({}) {
        return Err(invalid());
    }
    serde_json::from_slice(&reply.payload).map_err(|_| invalid())
}
