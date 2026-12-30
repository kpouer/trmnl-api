# trmnl-api

Rust types for the [TRMNL Device API](https://trmnl.com/api-docs#tag/device-api).

The crate provides, in the `device` module:

- `DisplayResponse`: the response of `GET /api/display`, (de)serializable with [serde](https://serde.rs);
- `SetupResponse`: the response of `GET /api/setup`, called once by a new device to get its API key;
- `headers`: constants for the HTTP header names sent by a device (authentication, battery, WiFi, screen size, firmware…).

It contains no HTTP client and no image decoding: those are left to the application.

## Installation

The Rust path of the crate is `trmnl_api`.

```toml
[dependencies]
trmnl-api = "0.1"
```

## Usage

```rust
use trmnl_api::device::{DisplayResponse, headers};

fn main() -> Result<(), serde_json::Error> {
    // Send this header, with your device API key, along with `GET /api/display`.
    println!("{}: <api key>", headers::ACCESS_TOKEN);

    let body = r#"{
        "status": 0,
        "image_url": "https://example.com/screen.png",
        "filename": "screen"
    }"#;
    let display: DisplayResponse = serde_json::from_str(body)?;

    assert_eq!(display.refresh_rate, 300); // default value
    println!("{:?}", display.image_url);
    Ok(())
}
```

This example also needs `serde_json` in your dependencies.

## Lenient deserialization

- Missing fields take their default value. `refresh_rate` defaults to 300 seconds.
- Unknown fields are kept in the `extra` field of each response.

## Development

```sh
cargo build
cargo test
cargo clippy --all-targets
cargo fmt
```

## License

[MIT](LICENSE)
