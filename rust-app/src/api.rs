use serde::{de::DeserializeOwned, Serialize};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], catch)]
    async fn invoke(command: &str, args: JsValue) -> Result<JsValue, JsValue>;
}

pub async fn raw(command: &str, args: impl Serialize) -> Result<JsValue, String> {
    // Tauri extracts arguments from a JavaScript object. Serialize nested maps as objects too.
    let args = args
        .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .map_err(|e| e.to_string())?;
    invoke(command, args)
        .await
        .map_err(|e| e.as_string().unwrap_or_else(|| format!("{e:?}")))
}

pub async fn call<T: DeserializeOwned>(command: &str, args: impl Serialize) -> Result<T, String> {
    serde_wasm_bindgen::from_value(raw(command, args).await?).map_err(|e| e.to_string())
}

pub async fn empty<T: DeserializeOwned>(command: &str) -> Result<T, String> {
    call(command, std::collections::BTreeMap::<String, String>::new()).await
}
