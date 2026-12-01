# VØRAX

A lightweight, native **COSMIC Desktop** panel companion applet written in Rust (`libcosmic`).

VØRAX lives in your COSMIC panel as an original high-contrast pixel-art cyber-slime, reacts in real time to your system's health (CPU, RAM, temperature, battery, uptime, and time of day), and opens a theme-aware **3×2 telemetry dashboard** where every card expands on-demand into a scrollable detail hatch.

<p align="center">
  <img src="docs/popup.png" alt="VØRAX 3x2 Telemetry Dashboard" width="640">
</p>

---

## Features

- **Native COSMIC theme adaptation**: Built with `libcosmic` (`iced`), automatically inheriting your COSMIC dark/light theme, accent color, rounded corners, and panel sizing.
- **Zero-waste on-demand polling**: ~20 MB RAM, ~0% CPU at idle. Reads `/proc` and `/sys` directly when closed; heavy detail queries (per-thread CPU, top processes, GPU clocks/processes, active sockets, physical disks, battery health/profiles) **only run while that detail view is open** and stop the instant you click **← Back**.
- **Hardware capability probing (`Composure`)**: Detects your machine's real capabilities once at startup (CPU thread count, NVIDIA / AMD DRM / Intel DRM GPU backend, Swap, `ss`, `lsblk`, NVMe hwmon, battery health/cycles, `system76-power` / `powerprofilesctl`) so unsupported metrics are gracefully omitted.
- **Clickable 3×2 dashboard with expandable detail views**:
  | Module | Card (Surface) | Expanded Detail View (Scrollable) |
  | --- | --- | --- |
  | **CPU** | `%` + package temp (`coretemp`/`k10temp`/`zenpower`) | Vertical per-thread bars + Top 5 CPU processes (`PID`, name, `%`) |
  | **RAM / SWAP** | Used/total RAM + Swap | Active / Cache / Swap breakdown + Top 5 processes by RSS |
  | **GPU / VRAM** | `%`, temp, VRAM | Model, Watts, Core/Mem clocks (MHz), detailed VRAM & active GPU processes |
  | **NETWORK** | `↓ / ↑` + sparkline | Larger live sparkline + sorted active sockets (`process → IP:port`) |
  | **DISK / STORAGE** | `R / W` + `/home` + sparkline | `/home` bar + all physical disks (`/sys/block`), mounted & `[UNMOUNTED]` partitions, NVMe temps |
  | **BATTERY** | `%` + `AC` / Watts | Real cell health (`%`), charge cycles, voltage & interactive power profile selector |
- **6 reactive mood states** (with customizable thresholds):
  | Mood | Sprite | Default Trigger |
  | --- | :---: | --- |
  | **Chill / Tranqui** | ![idle](assets/idle.png) | Everything is running smoothly |
  | **Melted / Derretido** | ![melted](assets/melted.png) | High CPU temperature (`>= 72°C`) |
  | **Dizzy / Mareado** | ![dizzy](assets/dizzy.png) | High RAM usage (`>= 80%`) |
  | **Tired / Cansado** | ![tired](assets/tired.png) | Long uptime (`>= 6h`) or low battery (`<= 30%`) |
  | **Scared / Asustado** | ![scared](assets/scared.png) | CPU spike (`>= 85%`) or critical battery (`<= 20%`) |
  | **Sleepy / Dormido** | ![sleep](assets/sleep.png) | Late night hours (`01:00–05:59`) |
- **Built-in tabbed settings menu (⚙)** persisted to `~/.config/vorax/config.toml`:
  - **General**: **English / Español**, **°C / °F**, and idle/open refresh intervals.
  - **Thresholds**: Tune every mood trigger (`CPU`, `RAM`, `Temp`, `Low/Critical Battery`, `Uptime`).
  - **Metrics**: Toggle any of the 6 modules on/off — disabled modules skip polling completely.
  - **Sprites**: Preview any of the 6 moods live or switch back to **Auto**.

### Expandable Detail Views (Light & Dark COSMIC Themes)

<p align="center">
  <img src="docs/cpulight.png" alt="VØRAX CPU Detail - Light Theme" width="48%">
  <img src="docs/ramdark.png" alt="VØRAX RAM/Swap Detail - Dark Theme" width="48%">
</p>

### Tabbed Configuration Menu

<p align="center">
  <img src="docs/congifdark.png" alt="VØRAX Tabbed Settings Menu" width="640">
</p>

---

## Requirements

- **COSMIC Desktop Environment** (Wayland)
- **Rust toolchain** `1.93+` (`rustup update stable`)
- Standard Wayland/XKB build headers (`pkg-config`, `libwayland-dev`, `libxkbcommon-dev`)
- *(Optional)* `nvidia-smi` for NVIDIA GPUs, `ss` (`iproute2`) for active sockets, `lsblk` for partition details, `system76-power` or `powerprofilesctl` for power profiles.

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
├── app.rs             # Elm application state, messages & on-demand detail lifecycle
├── composure.rs       # One-time hardware & tool capability detector
├── config/            # Persistent TOML config (thresholds, polling, metrics, display)
├── system/            # Direct /proc, /sys & hardware readers (cpu, memory, gpu, network, disk, battery)
├── mood.rs            # Reactive mood evaluation
├── sprites.rs         # Embedded PNG sprite set & pixel-art renderer
├── icons.rs           # Symbolic SVG card icons
├── i18n.rs            # English / Spanish localization
└── ui/
    ├── mod.rs         # Panel button & 3×2 dashboard layout
    ├── cards.rs       # Clickable bar & sparkline cards
    ├── sparkline.rs   # Live iced Canvas sparkline widget
    ├── detail/        # On-demand scrollable detail hatches (cpu, ram, gpu, network, disk, battery)
    └── settings/      # Tabbed settings drawer (general, thresholds, metrics, sprites)
```

---

## Roadmap

- [x] Modular architecture & persistent configuration (`~/.config/vorax/config.toml`)
- [x] Configurable thresholds, polling intervals, active metrics, ES/EN & °C/°F
- [x] Unified 3×2 dashboard with on-demand scrollable detail views & `Composure` capability detection
- [x] Original high-contrast cyber-slime sprites
- [ ] Frame-by-frame sprite animations (blinking, breathing, idle loops)
- [ ] Flatpak / `cosmic-flatpak` packaging for COSMIC Store

---

## License

MIT — feel free to fork, customize, and share!
