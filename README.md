# MonitorSteam

A tiny Windows background utility written in Rust that kills **Steam** (instead of leaving it minimized in the system tray) and closes **LuaTools** whenever you click the `X` button on the main Steam window.

## Why?

Clicking `X` on Steam only hides the window while keeping `steamwebhelper.exe` eating up RAM in the background, and LuaTools stays open in the tray. This tool watches for the main window visibility via Win32 APIs (`IsWindowVisible` / `EnumWindows`) and triggers a clean shutdown as soon as the window is closed.

- **~0.5 MB RAM** usage
- **0% CPU** idle impact
- Runs silently (`windows_subsystem = "windows"`), no console window

## Usage

1. Download `monitor_steam.exe` from the [**Releases**](../../releases) page (or build it yourself).
2. *(Optional)* To run it on boot, press `Win + R`, type `shell:startup`, and drop the `.exe` inside.
3. Double-click `monitor_steam.exe` to start it.

> **Note:** On first launch, Windows SmartScreen might warn you because the binary isn't code-signed. Click *More info* -> *Run anyway*.

## Build from source

Requires the Rust toolchain on Windows:

```bash
git clone https://github.com
cd YOUR_REPO
cargo build --release
```

The binary will be at `target/release/monitor_steam.exe`.

## Adding more processes

If you want to kill other apps when Steam closes, open `src/main.rs` and add another `kill_processes("YourApp.exe");` call inside `main()`, then recompile.

## License

MIT
