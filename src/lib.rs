mod classes;
mod components;
pub use components::COMPONENTS;
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use std::hash::{DefaultHasher, Hash, Hasher};

pub struct AprilUi;

impl ServiceProvider for AprilUi {
    fn register(&self, app: &mut Registrar) {
        app.views()
            .namespace("april", laravel::embed!("resources/views"))
            .minijinja(|env| {
                env.add_filter("april_twmerge", classes::merge);
                // Return an ordinary string so JSON is escaped in HTML attributes.
                env.add_filter("april_attr", |value: String| value);
                env.add_function("april_uid", || {
                    static NEXT: std::sync::atomic::AtomicU64 =
                        std::sync::atomic::AtomicU64::new(1);
                    format!(
                        "april-{}",
                        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                    )
                });
                env.add_function("april_heading", |value: laravel::view::minijinja::Value| {
                    value.to_string().parse::<i64>().unwrap_or(2).clamp(1, 6)
                });
                env.add_function("april_id", |value: String| {
                    let mut hash = DefaultHasher::new();
                    value.hash(&mut hash);
                    format!("april-{:x}", hash.finish())
                });
            });
        app.routing().assets("april", laravel::embed!("dist"));
    }
}
