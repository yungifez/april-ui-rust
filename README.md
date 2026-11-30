# April UI Rust POC

A small April UI package for Laravel Rust 0.1.0. The API will change as the framework develops.

## Requirements

- Rust 1.99 or newer
- Node.js 22 or newer

## Run

```sh
npm ci
npm run build
cargo run --example serve
```

Open the address printed by the server. The example uses `for_testing()` for a temporary key and in-memory services.
Use normal application configuration when integrating the package into an application.

## Register the package

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(april_ui_rust::AprilUi);
    })
```

Render `laravel::view("april::poc", ())` to show the demonstration.

```jinja
{% from "april::button" import button %}
{{ button("Save", attrs={"disabled": true, "id": "save"}) }}
{% call button(variant="outline") %}<strong>Save changes</strong>{% endcall %}
```

The button supports default, outline, and destructive variants. Caller content supports composed markup.
The dialog uses the original April UI Alpine factory and the Alpine focus plugin.
JavaScript starts Alpine once. Applications that own Alpine need a separate integration entry point in a future iteration.

The provider embeds templates and built assets. Override templates in `resources/views/vendor/april/`.
Assets use `/vendor/april/`; application files in `public/vendor/april/` override embedded files.

Attribute handling uses Laravel Rust's built-in `attributes()` helper.
It combines classes without resolving conflicting Tailwind utilities. This POC does not include `twMerge`.
The stylesheet must be rebuilt when template classes change.

## Check

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
npm run test:browser
```

Install Chromium once with `npx playwright install chromium` before running browser tests.

## Scope

This POC includes a button, a dialog, embedded assets, and a runnable example.
It does not include Livewire integration, an installer, or a stable component API.
The crate is private (`publish = false`) and pins Laravel Rust to 0.1.0.

The copied theme and dialog behavior come from April UI under the included MIT license.
