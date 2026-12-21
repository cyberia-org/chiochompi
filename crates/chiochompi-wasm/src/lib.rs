use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn videos_json(category: &str, query: &str) -> String {
    chiochompi_core::videos_json(category, query)
}

#[wasm_bindgen]
pub fn watchlist_summary_json(ids_csv: &str) -> String {
    chiochompi_core::watchlist_summary_json(ids_csv)
}

#[wasm_bindgen]
pub fn dino_prompt(seed: u32) -> String {
    chiochompi_core::dino_prompt(seed).to_string()
}

#[wasm_bindgen]
pub fn channel_meta_json() -> String {
    chiochompi_core::channel_meta_json()
}

#[wasm_bindgen]
pub fn channel_url() -> String {
    chiochompi_core::CHANNEL_URL.to_string()
}

#[wasm_bindgen]
pub fn categories_json() -> String {
    chiochompi_core::categories_json()
}

#[wasm_bindgen]
pub fn viewport_tier(width: u32) -> String {
    chiochompi_core::viewport_tier(width).to_string()
}
