//! The browser app: run with trunk (just serve, just pages).

mod app;
mod pocview;
mod sim;
mod studioview;

fn main() {
    console_error_panic_hook::set_once();
    xetal_microservices_site::store::install();
    // []TS reads the browser's clock (JavaScript's Date).
    xetal_clock::install(std::sync::Arc::new(xetal_webclock::Browser));
    yew::Renderer::<app::App>::new().render();
}
