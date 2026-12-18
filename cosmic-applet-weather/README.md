# COSMIC Weather Applet

A native weather applet for the COSMIC desktop environment (System76/Pop!_OS) that displays current weather conditions and forecasts using the free [open-meteo.com](https://open-meteo.com) API.

![COSMIC Weather Applet](docs/screenshot.png)

## Features

- 🌤️ **Current weather** - Temperature, condition, wind, humidity
- 📅 **Hourly forecast** - Next 6 hours at a glance
- 📍 **Auto-location** - Detects location via IP or manual coordinates
- ⚙️ **Highly configurable** - Units, update interval, panel display options
- 🌍 **Multi-language** - English and Portuguese (BR) included
- 🔔 **Severe weather notifications** - Optional alerts for storms, freezing rain, etc.
- 🎨 **Native COSMIC look** - Matches the desktop theme perfectly

## Installation

### From Source (Recommended)

```bash
# Install Rust if not already installed
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# Clone and build
git clone https://github.com/AndreNsFr/cosmic-applet-weather
cd cosmic-applet-weather
cargo build --release

# Install to user directory
mkdir -p ~/.local/bin
cp target/release/cosmic-applet-weather ~/.local/bin/

# Install desktop entry
mkdir -p ~/.local/share/applications
cp data/com.github.usuario.cosmic-applet-weather.desktop ~/.local/share/applications/
```

### Fedora (COPR - Coming Soon)

```bash
sudo dnf copr enable AndreNsFr/cosmic-applet-weather
sudo dnf install cosmic-applet-weather
```

## Configuration

Right-click the applet in the panel → **Preferences** to configure:

| Setting | Description | Default |
|---------|-------------|---------|
| **Latitude/Longitude** | Location coordinates (0,0 = auto-detect) | Auto-detect |
| **Location Name** | Custom display name | Auto from coordinates |
| **Temperature Unit** | Celsius or Fahrenheit | Celsius |
| **Wind Speed Unit** | km/h, m/s, mph, knots | km/h |
| **Precipitation Unit** | mm or inches | mm |
| **Update Interval** | Minutes between updates | 30 |
| **Show Icon in Panel** | Display weather icon | Yes |
| **Show Temperature in Panel** | Display temperature | Yes |
| **Show Condition in Panel** | Display condition text | No |
| **24h Time Format** | Use 24-hour clock | Yes |
| **Severe Weather Notifications** | Notify for storms, freezing rain | No |

## Development

### Prerequisites

- Rust 1.75+ (MSRV)
- COSMIC development libraries (`libcosmic`, `cosmic-applets-config`)

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run directly
cargo run
```

### Project Structure

```
cosmic-applet-weather/
├── Cargo.toml              # Package configuration
├── README.md               # This file
├── LICENSE                 # GPL-3.0-only
├── data/                   # Desktop entry and assets
├── i18n/                   # Translations (Fluent format)
│   ├── en/
│   ├── pt-BR/
│   └── i18n.toml
├── src/
│   ├── main.rs             # Entry point
│   ├── lib.rs              # Library exports
│   ├── localize.rs         # i18n setup
│   ├── weather.rs          # API client & data models
│   └── window.rs           # UI logic (panel button + popup)
```

### Adding Translations

1. Create new directory under `i18n/` (e.g., `i18n/es-ES/`)
2. Copy `i18n/en/cosmic_applet_weather.ftl` and translate
3. Add language code to `i18n.toml`
4. Submit PR!

## API Reference

Uses [Open-Meteo](https://open-meteo.com/) - free, no API key required:
- Current weather: `/v1/forecast` with `current_weather=true`
- Hourly forecast: `hourly=temperature_2m,relative_humidity_2m,precipitation_probability,precipitation,weathercode,windspeed_10m,winddirection_10m`
- Geocoding: `geocoding-api.open-meteo.com/v1/search`

## License

GPL-3.0-only - See [LICENSE](LICENSE) for details.

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run `cargo fmt` and `cargo clippy`
5. Submit a PR

## Acknowledgments

- [System76](https://system76.com) for COSMIC desktop
- [Open-Meteo](https://open-meteo.com) for free weather API
- [pop-os/cosmic-applets](https://github.com/pop-os/cosmic-applets) for reference implementations