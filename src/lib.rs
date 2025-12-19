use leptos::*;
use wasm_bindgen::prelude::*;

mod components;
mod cka_data;

use components::CkaWiki;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <CkaWiki />
    }
}

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    leptos::mount_to_body(App);
}
