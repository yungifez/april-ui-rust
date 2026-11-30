use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

/// Registers the POC templates and browser assets.
pub struct AprilUi;

impl ServiceProvider for AprilUi {
    fn register(&self, app: &mut Registrar) {
        app.views()
            .namespace("april", laravel::embed!("resources/views"));
        app.routing().assets("april", laravel::embed!("dist"));
    }
}
