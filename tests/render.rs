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

#[tokio::test]
async fn native_call_blocks_preserve_nested_markup_and_escape_text() {
    app()
        .scope(async || {
            let html = laravel::view(
                "fixtures::nested",
                BTreeMap::from([("title", "<script>Untrusted</script>")]),
            )
            .render()
            .unwrap();
            let html = html.as_str();
            assert!(html.contains("data-nested=\"yes\""));
            assert!(html.contains("sm:max-w-[425px]"));
            assert!(html.contains("<strong>Change your profile details.</strong>"));
            assert!(html.contains("<span>Close</span>"));
            assert!(html.contains("&lt;script&gt;Untrusted&lt;/script&gt;"));
            assert!(!html.contains("<script>"));
            assert_eq!(html.matches("data-slot=\"dialog\"").count(), 1);
            assert_eq!(html.matches("data-slot=\"dialog-title\"").count(), 1);
        })
        .await;
}

#[tokio::test]
async fn explicit_classes_replace_conflicting_component_defaults() {
    app()
        .scope(async || {
            let html = laravel::view("fixtures::class-overrides", ())
                .render()
                .unwrap();
            let html = html.as_str();
            assert!(html.contains("h-7 w-7"));
            assert!(!html.contains("h-10"));
            assert!(!html.contains("w-10"));
            assert!(html.contains("data-check=\"&lt;safe&gt;\""));
        })
        .await;
}

#[tokio::test]
async fn accordion_renders_arbitrary_data_lengths() {
    let application = app();
    for count in [0, 1, 3, 17, 100] {
        let items: Vec<_> = (0..count)
            .map(|index| {
                BTreeMap::from([
                    ("title", format!("Question {index}")),
                    ("content", format!("Answer {index}")),
                ])
            })
            .collect();
        application
            .scope(async || {
                let html = laravel::view(
                    "fixtures::accordion-list",
                    BTreeMap::from([("items", items)]),
                )
                .render()
                .unwrap();
                assert_eq!(
                    html.as_str()
                        .matches("data-slot=\"accordion-item\"")
                        .count(),
                    count
                );
                for index in 0..count {
                    assert!(html.as_str().contains(&format!("Question {index}")));
                    assert!(html.as_str().contains(&format!("Answer {index}")));
                }
            })
            .await;
    }
}
