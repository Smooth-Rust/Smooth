#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarEdge {
    Bottom,
    Top,
}

#[derive(Debug, Clone)]
pub struct IslandSpec {
    pub id: &'static str,
    pub enabled: bool,
    pub pin_tray_icons: bool,
}

pub fn default_islands(show_desktop: bool) -> Vec<IslandSpec> {
    vec![
        IslandSpec { id: "telemetry", enabled: true, pin_tray_icons: false },
        IslandSpec { id: "weather_clock", enabled: true, pin_tray_icons: false },
        IslandSpec { id: "center_pill", enabled: true, pin_tray_icons: false },
        IslandSpec { id: "pinned_apps", enabled: true, pin_tray_icons: true },
        IslandSpec { id: "storage_quota", enabled: true, pin_tray_icons: false },
        IslandSpec { id: "show_desktop", enabled: show_desktop, pin_tray_icons: false },
    ]
}
