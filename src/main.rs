mod islands;
mod pill;

use islands::{default_islands, BarEdge};
use pill::PillConfig;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut cfg = PillConfig {
        theme: "dark".to_string(),
        locale: "auto".to_string(),
        floating_panels: true,
        screenshot_hold_secs: 6,
        media_waveform: true,
        try_mode: false,
    };
    let mut edge = BarEdge::Bottom;
    let mut show_desktop = true;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--theme" if i + 1 < args.len() => {
                i += 1;
                cfg.theme = args[i].clone();
            }
            "--locale" if i + 1 < args.len() => {
                i += 1;
                cfg.locale = args[i].clone();
            }
            "--top" => edge = BarEdge::Top,
            "--no-floating" => cfg.floating_panels = false,
            "--no-show-desktop" => show_desktop = false,
            "--try" => cfg.try_mode = true,
            _ => {}
        }
        i += 1;
    }

    let enabled_islands: Vec<&str> = default_islands(show_desktop)
        .into_iter()
        .filter(|item| item.enabled)
        .map(|item| item.id)
        .collect();

    println!("{{");
    println!("  \"app\": \"Smooth\",");
    println!("  \"version\": \"v0.6.0\",");
    println!("  \"theme\": \"{}\",", cfg.theme);
    println!("  \"locale\": \"{}\",", cfg.locale);
    println!("  \"localeSupported\": {},", cfg.is_valid_locale());
    println!("  \"barEdge\": \"{:?}\",", edge);
    println!("  \"floatingPanels\": {},", cfg.floating_panels);
    println!("  \"tryMode\": {},", cfg.try_mode);
    println!("  \"islands\": [{}]", enabled_islands.iter().map(|s| format!("\"{}\"", s)).collect::<Vec<_>>().join(", "));
    println!("}}");
}
