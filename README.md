# VØRAX

A lightweight, native **COSMIC Desktop** panel companion applet written in Rust (`libcosmic`).

VØRAX lives in your COSMIC panel, reacts in real time to your system's health (CPU, RAM, temperature, battery, uptime, and time of day), and opens a native theme-aware telemetry popup with live GPU/VRAM stats and Disk/Network sparklines.

<p align="center">
  <img src="docs/popup.png" alt="VØRAX COSMIC Panel Applet" width="460">
</p>

---

## Features

- **Native COSMIC integration**: Built with `libcosmic` (`iced`), automatically inheriting your COSMIC dark/light theme, accent color, rounded corners, and panel sizing.
- **Ultra-lightweight**: ~20 MB RAM, ~0% CPU at idle. Reads `/proc` and `/sys` directly with zero external polling when closed (GPU stats are only queried while the popup is open).
- **6 reactive mood states**:
  | Mood | Sprite | Trigger |
  | --- | :---: | --- |
  | **Idle** | ![idle](assets/idle.png) | Everything is running smoothly |
  | **Melted** | ![melted](assets/melted.png) | High CPU temperature (`>= 72°C`) |
  | **Dizzy** | ![dizzy](assets/dizzy.png) | High RAM usage (`>= 80%`) |
  | **Tired** | ![tired](assets/tired.png) | Long uptime (`>= 6h`) or low battery (`<= 30%`) |
  | **Scared** | ![scared](assets/scared.png) | CPU spike (`>= 85%`) or critical battery (`<= 20%`) |
  | **Sleep** | ![sleep](assets/sleep.png) | Late night hours (`01:00–05:59`) |
- **Live telemetry grid**:
  - **CPU** usage & package temperature (`coretemp` / `k10temp` / `zenpower`)
  - **RAM** & **Swap** usage
  - **GPU** & **VRAM** (NVIDIA via `nvidia-smi`, AMD fallback via `/sys/class/drm`)
  - **Disk** I/O & **Network** throughput with real-time sparklines
- **Manual mood preview**: Click the **⚙** button in the popup header to test any sprite live or switch back to **Auto**.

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

---

## Uninstall

```bash
rm -f ~/.local/bin/vorax \
      ~/.local/share/applications/io.github.emalhaolautaro.Vorax.desktop \
      ~/.local/share/icons/hicolor/64x64/apps/io.github.emalhaolautaro.Vorax.png
```

---

## Roadmap

- [ ] Frame-by-frame sprite animations (blinking, breathing, idle loops)
- [ ] Configurable thresholds via `cosmic-config`
- [ ] Custom sprite packs support

---

## License

MIT — feel free to fork, customize, and share!
