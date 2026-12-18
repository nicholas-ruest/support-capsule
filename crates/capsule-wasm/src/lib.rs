#![forbid(unsafe_code)]
use capsule_export::ExportPort;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub fn sanitize(input: &str, salt: &str) -> Result<String, JsValue> {
    let capsule =
        capsule_app::process(input, salt).map_err(|e| JsValue::from_str(&e.to_string()))?;
    capsule_export::LocalExport
        .serialize(&capsule)
        .map(|export| export.serialized)
        .map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn verify_capsule_json(input: &str) -> bool {
    serde_json::from_str(input).is_ok_and(|capsule| capsule_app::verify_capsule(&capsule))
}

#[cfg(test)]
mod tests {
    #[test]
    fn native_contract_smoke() {
        assert!(capsule_app::process("user=a@b.co", "x").is_ok());
    }
}
