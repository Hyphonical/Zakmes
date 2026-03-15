mod app;
mod components;
mod hooks;
mod registry;
mod settings;
mod toast;
mod tools;
mod util;

fn main() {
	console_error_panic_hook::set_once();
	wasm_logger::init(wasm_logger::Config::default());
	leptos::mount::mount_to_body(app::App);
}
