# VØRAX

A lightweight, native **COSMIC Desktop** panel companion applet written in Rust (`libcosmic`).

VØRAX lives in your COSMIC panel, reacts in real time to your system's health (CPU, RAM, temperature, battery, uptime, and time of day), and opens a wide, theme-aware **3×3 telemetry dashboard** with a tabbed configuration menu persisted to `~/.config/vorax/config.toml`.

<p align="center">
  <img src="docs/popup.png" alt="VØRAX 3x3 Telemetry Popup" width="620">
</p>

---

## Features

- **Native COSMIC theme adaptation**: Built with `libcosmic` (`iced`), automatically inheriting your COSMIC dark/light theme, accent color, rounded corners, and panel sizing — no custom theme hacks required.
- **Ultra-lightweight**: ~20 MB RAM, ~0% CPU at idle. Reads `/proc` and `/sys` directly with zero external polling when closed (GPU and Storage are only queried while the popup is open, and disabled metrics are skipped completely).
- **3×3 live telemetry grid**:
  - **Row 1**: **CPU** (`%` + package temp via `coretemp` / `k10temp` / `zenpower`) · **GPU** (`%` + temp) · **NETWORK** (`↓ / ↑` + sparkline)
  - **Row 2**: **RAM** · **VRAM** (NVIDIA via `nvidia-smi`, AMD fallback via `/sys/class/drm`) · **SWAP**
  - **Row 3**: **DISK** (`R / W` + sparkline) · **STORAGE** (`/home`, fallback to `/`) · **BATTERY** (`%` + `AC` / real-time Watts)
- **6 reactive mood states** (with customizable thresholds):
  | Mood | Sprite | Default Trigger |
  | --- | :---: | --- |
  | **Chill / Tranqui** | ![idle](assets/idle.png) | Everything is running smoothly |
  | **Melted / Derretido** | ![melted](assets/melted.png) | High CPU temperature (`>= 72°C`) |
  | **Dizzy / Mareado** | ![dizzy](assets/dizzy.png) | High RAM usage (`>= 80%`) |
  | **Tired / Cansado** | ![tired](assets/tired.png) | Long uptime (`>= 6h`) or low battery (`<= 30%`) |
  | **Scared / Asustado** | ![scared](assets/scared.png) | CPU spike (`>= 85%`) or critical battery (`<= 20%`) |
  | **Sleepy / Dormido** | ![sleep](assets/sleep.png) | Late night hours (`01:00–05:59`) |
- **Built-in tabbed settings menu (⚙)**:
  - **General**: Switch between **English / Español**, **°C / °F**, and idle/open refresh intervals.
  - **Thresholds**: Tune every mood trigger (`CPU`, `RAM`, `Temp`, `Low/Critical Battery`, `Uptime`).
  - **Metrics**: Toggle any of the 9 cards on/off — disabled cards also skip their underlying sensor queries.
  - **Sprites**: Preview any of the 6 moods live or switch back to **Auto**.

### Adapts to Dark & Light COSMIC Themes

<p align="center">
  <img src="docs/config.png" alt="VØRAX Settings - Dark Theme" width="48%">
  <img src="docs/config2.png" alt="VØRAX Settings - Light Theme" width="48%">
</p>

---

## Requirements

- **COSMIC Desktop Environment** (Wayland)
- **Rust toolchain** `1.93+` (`rustup update stable`)
- Standard Wayland/XKB build headers (`pkg-config`, `libwayland-dev`, `libxkbcommon-dev`)
- *(Optional)* `nvidia-smi` for NVIDIA GPU/VRAM stats (AMD GPUs are read automatically from sysfs)

---

## Installation

```bash
git clone https://github.com/emalhaolautaro/vorax.git
cd vorax
cargo build --release
./install.sh
```

`install.sh` installs:
- Binary → `~/.local/bin/vorax`
- Icon → `~/.local/share/icons/hicolor/64x64/apps/io.github.emalhaolautaro.Vorax.png`
- Desktop entry → `~/.local/share/applications/io.github.emalhaolautaro.Vorax.desktop`

Then add **VØRAX** to your panel:
1. Open **COSMIC Settings** → **Desktop** → **Panel** *(or Dock)* → **Configure panel applets**.
2. Click **Add applet** and select **VØRAX**.

Configuration is automatically stored in `~/.config/vorax/config.toml` and can also be edited directly.

---

## Uninstall

```bash
rm -f ~/.local/bin/vorax \
      ~/.local/share/applications/io.github.emalhaolautaro.Vorax.desktop \
      ~/.local/share/icons/hicolor/64x64/apps/io.github.emalhaolautaro.Vorax.png
rm -rf ~/.config/vorax
```

---

## Project Structure

```text
src/
├── main.rs            # Entry point (`cosmic::applet::run`)
├── app.rs             # Elm application state & message loop
├── config/            # Persistent TOML config (thresholds, polling, metrics, display)
├── system.rs          # Direct /proc, /sys, GPU & storage readers
├── mood.rs            # Reactive mood evaluation
├── sprites.rs         # Embedded PNG sprite set & pixel-art renderer
├── icons.rs           # Symbolic SVG card icons
├── i18n.rs            # English / Spanish localization
└── ui/                # Panel button, 3×3 telemetry cards, Canvas sparklines & tabbed settings
```

---

## Roadmap

- [x] Modular architecture & persistent configuration (`~/.config/vorax/config.toml`)
- [x] Configurable thresholds, polling intervals, active metrics, ES/EN & °C/°F
- [ ] Frame-by-frame sprite animations (blinking, breathing, idle loops)
- [ ] Custom external sprite packs support

---

## License

MIT — feel free to fork, customize, and share!
