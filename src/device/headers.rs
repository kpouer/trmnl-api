/// Device API key, used for authentication.
pub const ACCESS_TOKEN: &str = "Access-Token";
/// Device identifier (MAC address). From the BYOS guide, not in the OpenAPI spec.
pub const ID: &str = "ID";
/// Current refresh rate. From the BYOS guide, not in the OpenAPI spec.
pub const REFRESH_RATE: &str = "Refresh-Rate";
/// Battery voltage, e.g. `3.7`.
pub const BATTERY_VOLTAGE: &str = "Battery-Voltage";
/// Battery charge in percent, e.g. `69.4`.
pub const PERCENT_CHARGED: &str = "Percent-Charged";
/// Number of batteries (1 or 2).
pub const BATTERY_COUNT: &str = "Battery-Count";
/// Whether the device is plugged into power.
pub const BATTERY_CHARGING: &str = "Battery-Charging";
/// Battery health, from -1 to 100.
pub const BATTERY_HEALTH: &str = "Battery-Health";
/// Battery current, -1 or more.
pub const BATTERY_CURRENT: &str = "Battery-Current";
/// Battery temperature in Celsius.
pub const BATTERY_TEMP: &str = "Battery-Temp";
/// Current / max capacity ratio (`-1/-1` on fault).
pub const BATTERY_CAPACITY: &str = "Battery-Capacity";
/// Whether USB power is connected (`"true"` or `"false"`).
pub const USB_CONNECTED: &str = "USB-Connected";
/// WiFi band (`"2.4"` or `"5"`).
pub const WIFI_BAND: &str = "WiFi-Band";
/// WiFi signal strength, e.g. `-69`.
pub const RSSI: &str = "RSSI";
/// Firmware device model, e.g. `og`, `x`.
pub const MODEL: &str = "Model";
/// Identifier of the fitted ePaper panel.
pub const PANEL_REV: &str = "Panel-Rev";
/// Factory VCOM_DC code (-1 when none).
pub const PANEL_VCOM: &str = "Panel-Vcom";
/// 98 hex digits from the panel OTP.
pub const PANEL_OTP: &str = "Panel-Otp";
/// Firmware version, e.g. `0.0.1`.
pub const FW_VERSION: &str = "FW-Version";
/// Firmware commit hash (development channel).
pub const FW_COMMIT: &str = "FW-Commit";
/// Screen width, e.g. `800`.
pub const WIDTH: &str = "Width";
/// Screen height, e.g. `480`.
pub const HEIGHT: &str = "Height";
/// Special function, e.g. `"identify"`, `"sleep"`.
pub const SPECIAL_FUNCTION: &str = "Special-Function";
/// Whether to base64-encode the image.
pub const BASE64: &str = "BASE64";
/// Environmental sensor data.
pub const SENSORS: &str = "Sensors";
/// Whether the previous image came from cache.
pub const IMAGE_CACHED: &str = "Image-Cached";
/// Seconds awake during the last cycle.
pub const WAKE_TIME: &str = "Wake-Time";
