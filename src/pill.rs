pub const SUPPORTED_LOCALES: &[&str] = &[
    "en", "cs", "de", "es", "fr", "it", "hu", "pl",
    "pt", "vi", "tr", "ru", "ja", "ko", "zh-Hans", "zh-Hant",
];

#[derive(Debug, Clone)]
pub struct PillConfig {
    pub theme: String,
    pub locale: String,
    pub floating_panels: bool,
    pub screenshot_hold_secs: u8,
    pub media_waveform: bool,
    pub try_mode: bool,
}

impl PillConfig {
    pub fn is_valid_locale(&self) -> bool {
        self.locale == "auto" || SUPPORTED_LOCALES.contains(&self.locale.as_str())
    }
}
