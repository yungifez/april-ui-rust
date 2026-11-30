use april_ui_rust::AprilUi;
use laravel::prelude::*;
use std::process::ExitCode;

async fn home() -> laravel::view::View {
    laravel::view("april::poc", ())
}

fn main() -> ExitCode {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(AprilUi);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", home);
            });
        })
        .run()
}
