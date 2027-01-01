use serde::{Deserialize, Serialize};

pub mod headers;
pub mod paths;

/// Response from `GET /api/display`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct DisplayResponse {
    pub status: i32,
    /// Absolute URL of the PNG image to display.
    pub image_url: Option<String>,
    /// Filename of the image (without extension).
    pub filename: Option<String>,
    /// Seconds to wait before polling again.
    pub refresh_rate: u64,
    /// Whether the device should factory-reset.
    pub reset_firmware: bool,
    /// Whether the device should update its firmware.
    pub update_firmware: bool,
    /// Firmware download URL (present when `update_firmware` is true).
    pub firmware_url: Option<String>,
    /// Special function requested by the server (e.g. "identify").
    pub special_function: String,
    /// Action to perform (e.g. "identify").
    pub action: Option<String>,
    /// Raw JSON for debugging / unknown fields.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Default for DisplayResponse {
    fn default() -> Self {
        Self {
            status: 0,
            image_url: None,
            filename: None,
            refresh_rate: 300,
            update_firmware: false,
            reset_firmware: false,
            firmware_url: None,
            special_function: String::new(),
            action: None,
            extra: serde_json::Map::new(),
        }
    }
}

/// Response from `GET /api/setup`.
///
/// The device calls this endpoint once, after WiFi setup, to trade its MAC
/// address (sent in the [`headers::ID`] header) for an API key. The firmware
/// also sends [`headers::FW_VERSION`] and [`headers::MODEL`].
///
/// Based on the example of the BYOS guide: <https://docs.trmnl.com/go/diy/byos>.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct SetupResponse {
    /// `200` on success, any other value is a failed setup.
    pub status: i32,
    /// API key to send in the [`headers::ACCESS_TOKEN`] header of later requests.
    pub api_key: Option<String>,
    /// Short device identifier, e.g. `ABC123`.
    pub friendly_id: Option<String>,
    /// Absolute URL of the setup image to display.
    pub image_url: Option<String>,
    /// Message to show to the user, e.g. registration instructions.
    pub message: Option<String>,
    /// true when the device is linked to an account. The firmware then skips the setup screen.
    pub is_paired: bool,
    /// Raw JSON for debugging / unknown fields.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SetupResponse {
    /// If the status is 200 then it is a success
    pub fn is_success(&self) -> bool {
        self.status == 200
    }
}
