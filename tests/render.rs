use april_ui_rust::AprilUi;
use laravel::Application;
use std::collections::BTreeMap;

fn app() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(AprilUi);
        })
        .with_views(|views, _| {
            views.namespace(
                "fixtures",
                concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures"),
            );
        })
        .create()
}

#[tokio::test]
async fn renders_composed_templates() {
    app()
        .scope(async || {
            let html = laravel::view("april::poc", ()).render().unwrap();
            let html = html.as_str();
            assert!(html.contains("<span>Composed content</span>"));
            assert!(html.contains("data-slot=\"dialog-content\""));
            assert!(html.contains("name=\"name\""));
            assert!(html.contains("/vendor/april/april.js"));
        })
        .await;
}

#[tokio::test]
async fn escapes_text_and_forwards_attributes() {
    app()
        .scope(async || {
            let html = laravel::view(
                "fixtures::button",
                BTreeMap::from([("label", "<script>\"&")]),
            )
            .render()
            .unwrap();
            let html = html.as_str();
            assert!(!html.contains("<script>"));
            assert!(html.contains("&lt;script&gt;"));
            assert!(html.contains("data-test=\"forwarded\""));
            assert!(html.contains("disabled"));
            assert!(html.contains("custom-button"));
            assert!(html.contains("data-slot=\"button\""));
        })
        .await;
}

#[tokio::test]
async fn renders_every_component() {
    let names = april_ui_rust::COMPONENTS;
    let mut failures = Vec::new();
    let application = app();
    for name in names {
        let result = application
            .scope(async || {
                laravel::view("fixtures::all", BTreeMap::from([("component_name", *name)])).render()
            })
            .await;
        if let Err(error) = result {
            failures.push(format!("{name}: {error:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[tokio::test]
async fn escapes_configuration_in_alpine_attributes() {
    app()
        .scope(async || {
            let html = laravel::view(
                "fixtures::expressions",
                BTreeMap::from([("payload", "\"'><script>alert(1)</script>")]),
            )
            .render()
            .unwrap();
            assert!(!html.as_str().contains("<script>"));
            assert!(html.as_str().contains("&quot;"));
            assert!(html.as_str().contains("Announcement"));
        })
        .await;
}
