# April UI Rust

April UI components for Laravel Rust 0.1.0, rendered with MiniJinja and powered by Alpine.js.
Version 0.1.0 is an initial POC with 109 component templates.

[Documentation and previews](https://yungifez.github.io/april-ui-docs-rust/) · [crates.io](https://crates.io/crates/april-ui-rust) · [Original April UI](https://aprilui.dev)

## Status and limitations

- **Early POC:** the API can change as Laravel Rust develops. Compatibility with later framework versions is not established.
- **Pinned framework:** this release requires Laravel Rust `=0.1.0`, its `minijinja` feature, and Rust 1.99 or later.
- **JavaScript interactions:** Rust renders the templates. Alpine.js handles browser state, keyboard controls, and interactive behavior.
- **No Livewire integration:** the PHP package's Livewire bindings and server-side data-table adapter are not supported.
- **Native MiniJinja API:** use macros, caller blocks, and direct content arguments. Blade tags and named slots are not available.
- **No PHP tooling or Rust starter kit:** Artisan publishing, update, doctor, and MCP commands belong to the PHP package.
- **Application integration:** connect server validation and data loading yourself. Pass validation text through `input_group(message=...)`.
- **Tailwind scope:** the prebuilt stylesheet covers package components. Compile additional application utilities with your own Tailwind CSS 4 build.
- **Class merging:** the Rust `tw_merge` crate resolves utility conflicts. PHP `tailwind_merge` configuration is not supported.
- **Port coverage:** 109 templates are included. This does not guarantee complete API or visual parity with every PHP component and integration.

The port has automated render and browser checks. Treat this release as a POC to evaluate and iterate on.
This is an independent port, not an official Laravel package.

## Install

Add the published crate to an existing Laravel Rust application:

```sh
cargo add april-ui-rust@0.1.0
```

Enable MiniJinja on your Laravel Rust dependency. The dependency entries are:

```toml
[dependencies]
laravel = { package = "laravel-rust", version = "=0.1.0", default-features = false, features = ["minijinja"] }
april-ui-rust = "0.1.0"
```

Keep any other Laravel Rust features your application needs.
The crate includes prebuilt styles and scripts. Node.js is required only when rebuilding those assets.

### Register the provider

Add `AprilUi` to your existing application configuration:

```rust
use april_ui_rust::AprilUi;
use laravel::Application;

Application::configure()
    .with_providers(|providers| {
        providers.add(AprilUi);
    })
    // Keep your routes and other application configuration here.
    .create();
```

### Load the assets

Add these tags to the `<head>` of your MiniJinja layout:

```jinja
<link rel="stylesheet" href="{{ vendor_asset('april', 'april.css') }}">
<script defer src="{{ vendor_asset('april', 'april.js') }}"></script>
```

The standalone script starts Alpine and includes its focus, collapse, and anchor plugins. Load it once.

### Render a component

```jinja
{% import "april::ui" as april %}

{{ april.button("Save", variant="outline", attrs={"id": "save"}) }}

{% call april.button() %}
    <strong>Save changes</strong>
{% endcall %}
```

The first argument supplies the main content. A native caller block supplies nested markup.
Use direct arguments such as `trigger`, `content`, `title`, and `description` for auxiliary content.
Use `attrs` for root attributes, and `trigger_attrs` or `content_attrs` where supported.
Plain strings are escaped. Capture markup with a MiniJinja `{% set %}` block:

```jinja
{% import "april::ui" as april %}

{% set dialog_trigger %}
    {{ april.button("Edit profile") }}
{% endset %}

{% call april.dialog(trigger=dialog_trigger) %}
    {{ april.dialog_header(title="Edit profile", description="Update your details.") }}
    {{ april.input(attrs={"name": "name", "placeholder": "Your name"}) }}
    {{ april.button("Close", attrs={"x-bind": "closeButton"}) }}
{% endcall %}
```

You can also import individual macros, such as `{% from "april::button" import button %}`.
Each component exports a `component` alias. `COMPONENTS` lists the package's component view names.
The carousel's loop prop is `looping`, because MiniJinja reserves `loop`.

## Optional editor

Load the editor bundle before the standalone script, only on pages that render `april.editor()`:

```jinja
<script defer src="{{ vendor_asset('april', 'editor.js') }}"></script>
<script defer src="{{ vendor_asset('april', 'april.js') }}"></script>
```

TipTap stays out of the core bundle. The editor stores HTML; connect persistence and validation in your application.

## Existing Alpine applications

Use `april.esm.js` instead of the standalone script when your application already starts Alpine.
Resolve its URL with `vendor_asset('april', 'april.esm.js')`, or copy the file into your application bundle.
Import `registerApril`, register Alpine's focus, collapse, and anchor plugins, then call `registerApril(Alpine)` before starting Alpine once.

For the editor, import `editor` from `editor.esm.js` and register it with `Alpine.data('editor', editor)` before starting Alpine.
Both ESM files are included in the crate's `dist` directory and registered as vendor assets.

## Overrides and application styles

The provider embeds component views and assets.
Laravel Rust loads application overrides from `resources/views/vendor/april/` and `public/vendor/april/`.
Copy only the files you need from the package's `resources/views` or `dist` directory.

Use your application's Tailwind CSS 4 build for classes added to application templates.
The package's `resources/theme.css` contains its theme tokens and component selectors for integration with a custom build.

Interactive tables accept `data`, `columns`, and pagination options. Use `cellSlots` keyed by column key for custom cells.
Handle query and selection events in your application when another system owns the data.

## Develop locally

Clone this repository and the [docs repository](https://github.com/yungifez/april-ui-docs-rust) into sibling directories.
The docs use a Cargo path dependency to test the local library.
Node.js 22 or later is required to rebuild assets.

```sh
git clone https://github.com/yungifez/april-ui-rust.git
git clone https://github.com/yungifez/april-ui-docs-rust.git
cd april-ui-rust
npm ci
npm run build
cd ../april-ui-docs-rust
npm ci
npm run build
cp .env.example .env
cargo run -- key:generate
cargo run -- serve --host 127.0.0.1 --port 8788
```

Copy `.env.example` only if `.env` does not exist. Open http://127.0.0.1:8788.
Restart the docs server after changing Rust or embedded content. Rebuild assets after changing JavaScript or styles.
The package also includes `cargo run --example serve`, which uses temporary testing configuration.

## Check

Run these commands in the library checkout:

```sh
npm ci
npm run build
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
npx playwright install chromium
npm run test:browser
```

The docs repository contains the component-page and interaction browser checks.

## License

MIT. The original April UI markup, theme, and JavaScript use the included [license](LICENSE.md).
