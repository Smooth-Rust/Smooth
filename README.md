# Smooth v0.6.0 — Native Rust Glass Shell for Win11

**Smooth** (`fursonek/smooth` **v0.6.0**, GPL-3.0) replaces the default Win11 taskbar, Start menu, Alt+Tab switcher, and quick settings with a single native **Rust** binary drawn directly by the OS compositor — no browser engine, no background daemon, and no account required.

<img width="1280" height="360" alt="images1" src="https://github.com/user-attachments/assets/d44b9163-4526-4881-9005-ba5e15c6e0a4" />
<img width="1600" height="866" alt="images2" src="https://github.com/user-attachments/assets/0fa70226-e8a1-4b47-99ed-4e827dc2118f" />

## Glass Islands & Live Pill Workspace

- **Modular Glass Bar**: Independent draggable islands for open apps, date & weather, CPU/RAM/disk/network telemetry, AI plan limits, GitHub activity, and screen time — with per-monitor app filtering and auto-hide edge reveal.
- **Interactive Center Pill**: Surfaces live media waveforms with track controls, running timers, incoming login codes, mic/camera indicators, and a full home panel featuring drag-and-drop file stash, calendar natural-language events, and focus mode.
- **Visual Clipboard & Screenshot Catcher**: Press `Win+V` to search texts, links, hex colors, files, and image thumbnails; freshly taken screenshots slide into the pill ready to annotate or drag straight into any window.
- **16-Language Localization (`v0.6.0`)**: Auto-follows system locale across English, Russian, German, French, Spanish, Polish, Czech, Japanese, Korean, Chinese (Simplified/Traditional), and more, plus a dedicated Show Desktop corner island and safe `smooth --try` side-by-side mode.
<img width="1600" height="866" alt="images3" src="https://github.com/user-attachments/assets/0c9b26ba-8f31-4802-9915-86d6e62c459d" />

## Rust Layout Configurator CLI

Build the included **Rust** island layout and theme profile helper with Cargo (`1.80+`):

```bash
cargo run -- --theme dark --locale auto --floating-panels --show-desktop
```

Supports generating custom island ordering presets (`apps`, `pill`, `telemetry`, `weather`, `tray`, `show_desktop`) and validating multi-monitor safe-area reservations.
<img width="1500" height="694" alt="images4" src="https://github.com/user-attachments/assets/0ef42bf0-e5b8-45c1-8f07-5f20461c0b75" />
