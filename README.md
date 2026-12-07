# Desktop Cat Companion (`miri`)

[![CI](https://github.com/toruu7/miri/actions/workflows/ci.yml/badge.svg)](https://github.com/toruu7/miri/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/toruu7/miri)](https://github.com/toruu7/miri/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A lightweight, pure-CPU 2.5D desktop cat companion for Windows 10/11 written in Rust. Your cat types along with you, tracks your mouse cursor, purrs when you scratch its head, grooms and stalks your cursor when you pause, greets you when you come back, and protects your screen with built-in privacy modes — all with zero GPU or UIAutomation overhead and about 12 MB of RAM.

![Desktop Cat Companion Showcase](docs/screenshots/showcase.png)

## Download & Run (Windows 10/11)

1. Download the latest **`miri-v*-windows-x86_64.zip`** from [**GitHub Releases**](https://github.com/toruu7/miri/releases/latest).
2. Extract **all files into the same folder** (`cat-overlay.exe` and `cat-designer.exe` must live in the same directory).
3. Double-click **`cat-overlay.exe`**. The cat will appear on your screen and add an icon to the Windows system tray.

> **SmartScreen note:** Releases are currently unsigned open-source builds, so Windows Defender SmartScreen may display a prompt on first launch (*More info → Run anyway*). You can verify the download checksum or [build from source](#building-from-source) at any time.

---

## Highlights

- **Pure-CPU 2.5D Vector Renderer (`tiny-skia`):** Crisp cel-shaded vector animation with Win32 layered compositing (`UpdateLayeredWindowIndirect`), adaptive dark-coat rim highlights, and **zero GPU or UIAutomation DLL imports**.
- **Near-Zero Idle Footprint (`0 wakeups/sec`):** Automatically steps down across 4 pacing tiers (`60 FPS` → `24 FPS` → `12 FPS` → `0 FPS` parked sleep) once your input goes idle.
- **Privacy by Construction:**
  - **Zone-Anonymized Typing (default):** Shows natural side-matched paw rhythm on the keyboard without revealing which exact keys you press.
  - **Privacy Tail Curtain (`Ctrl+Alt+P`):** Curls the cat's fluffy tail over the keyboard with politely averted eyes, suppresses pop-ups, and pauses key tracking. Also triggers automatically when locking Windows or focusing recognized password managers when **Privacy Heuristics** are enabled.
  - **Showcase Mode (opt-in):** Enable in Cat Designer or the tray menu for exact 1:1 key highlights, printed keycap legends, and floating key pop-ups.
- **15 Built-In Coat Presets + Cat Designer:** Switch between *Midnight, Luna, Mochi, Pepper, Marmalade, Siamese, Calico, Tortie, Ginger Tabby, Russian Blue, Cream Puff, Oreo, Bengal, Snowshoe,* and *Sakura* — or customize any coat, eye pair (including heterochromia), whiskers, keyboard, and mouse in **Cat Designer**.
- **Multi-Monitor & Streamer Ready:**
  - Tray submenus for **Move to Monitor**, **Snap Position** (corners), **Scale** (`Mini 0.6x`, `Small 0.85x`, `Normal 1.0x`, `Large 1.5x`), and **Auto-Start on Login**.
  - **OBS Capture Stage:** Optional non-topmost standard window with configurable chroma-key backdrop color for clean OBS Window/Game Capture.
  - **Fullscreen Auto-Hide:** Automatically hides when a fullscreen app or game runs on the same monitor (configurable to *Same Monitor*, *Any Monitor*, or *Disabled*).

---

## Living Behaviors

![Living behaviors: grooming, hunting, stalking, slow blink, unlock greeting, break reminder](docs/screenshots/behaviors.png)

- **Idle fidgets** (3–13 s idle): grooms a raised paw with little licks, flicks its tail tip, or swivels an ear.
- **Sleep:** yawns, then settles into a low bread-loaf pose with paws tucked under its chin, tail wrapped forward, and slow deep breaths. Waking it plays a short stretch.
- **Mood-driven rhythm:** breathing and tail sway speed up when you type fast or move the mouse quickly, and slow down when it's content or asleep. The tail swishes while you're in a typing flow.
- **Typing reactions:** a burst of Backspaces flattens its ears in sympathy; pressing Enter after a long run earns an approving nod. Only key *types* are used, never characters.
- **Stalk & pounce:** leave the cursor lingering near (not on) the cat and it crouches low and wiggles its rear; click while it's stalking and it pounces.
- **Time of day:** dozes off sooner late at night and gives a longer stretch on its first wake of the morning.
- **Unlock greeting:** after you've been away for a minute or more, it greets you with happy eyes, a blush, and a little heart.
- **Break reminder (opt-in):** after a long continuous typing streak it pops a gentle *BREAK?* bubble.
- **Sounds (opt-in, off by default):** a soft purr while you scratch its head, a chirp when it greets or pounces, and a meow for the break reminder — synthesized at runtime, no audio files.
- **Accessories:** bow, bell collar, scarf, beanie, party hat, witch hat, flower crown, or *Seasonal* (changes with the month).

Every behavior can be switched off from the tray's **Behaviors** submenu or in Cat Designer → *Window & Privacy*.

### Accessories

Pick an accessory and its color in Cat Designer → *Cat Coat & Eyes*. *Seasonal* follows the calendar: a beanie in winter, a bow in February, a flower crown in spring, a witch hat in October.

![Accessories: bow, bell collar, scarf, beanie, seasonal witch hat, flower crown](docs/screenshots/accessories.png)

---

## Controls & Shortcuts

### Mouse Interactions
- **Drag to Move** *(when unlocked)*: Left-drag anywhere on the cat or desk to reposition across any monitor. Positions are remembered per monitor.
- **Head Scratching:** Rub the pointer back and forth over the cat's head to make it lean into the touch, flatten its ear, squint, and blush. Works **both when unlocked and while Click-Through Lock is active** (paused if opacity `< 0.15` or Privacy Mode is active).
- **Slow Blink:** Rest the pointer still on an awake cat's head for about a second and it slow-blinks back at you (the feline "I trust you").
- **Hunting Instinct:** Fast mouse sweeps and clicks dilate the cat's pupils, perk its ears, and make its tail lash; it calms down within a couple of seconds.
- **Menu:** Right-click the cat *(when unlocked)* or click the **system tray icon** to switch presets, snap corners, change monitors/scale, toggle privacy/capture stage, or open **Cat Designer**.

### Global Hotkeys

| Default Hotkey | Action | Details |
| :--- | :--- | :--- |
| `Ctrl+Alt+L` | **Toggle Click-Through Lock** | Passes mouse clicks through to apps behind the cat (disables dragging and right-click on the cat; hover head-scratching stays active). Opacity below `0.15` also locks click-through automatically. |
| `Ctrl+Alt+P` | **Toggle Privacy Mode** | Curls tail over keyboard, averts eyes, hides floating pop-ups, and masks live key/mouse tracking. |
| `Ctrl+Alt+D` | **Open Cat Designer** | Launches `cat-designer.exe` (`0 MB` retained RAM once closed). |

> **Rescue Escape Hatch:** If you ever lose the cat off-screen, lock click-through, or make it nearly invisible, simply launch **`cat-overlay.exe`** a second time. It unlocks click-through, restores opacity to `1.0` if below `0.25`, clamps the overlay onto a visible screen area, and opens Cat Designer.

---

## Cat Designer (`cat-designer.exe`)

Launch **Cat Designer** from the tray menu or with `Ctrl+Alt+D` to preview poses live (including *Groom, Hunt, Stalk, Slow Blink,* and *Greet*), customize fur & marking patterns and accessories, toggle living behaviors and sounds, adjust keyboard/mouse themes, configure privacy/opacity/scale/fullscreen-hide behavior, or inspect diagnostics. Closing Designer exits its process completely so zero UI memory stays resident.

![Desktop Cat Designer](docs/screenshots/cat-designer.png)

---

## Configuration & Data Paths

Settings and custom profiles are stored under your Windows user profile:

- **Config:** `%APPDATA%\DesktopCat\config.json`
- **Custom Profiles:** `%APPDATA%\DesktopCat\profiles\<uuid>.json`
- **Rolling Logs:** `%LOCALAPPDATA%\DesktopCat\logs\overlay.log` *(redacted: never logs keycodes, typed characters, or window titles)*

### Common `config.json` Options

| Key | Type / Values | Description |
| :--- | :--- | :--- |
| `active_profile_id` | `"builtin:midnight"`, `"user:<uuid>"` | Active cat coat & peripheral profile. |
| `scale` | `0.4` – `2.4` (default `1.0`) | Window scale factor. |
| `opacity` | `0.05` – `1.0` (default `1.0`) | Overlay transparency (`< 0.15` forces click-through). |
| `click_through_locked` | `bool` | Whether mouse clicks pass through the overlay. |
| `showcase_mode` | `bool` | Show exact key highlights instead of Zone-Anonymized typing. |
| `show_floating_popups` | `bool` | Float pressed keycap badges (requires `showcase_mode`). |
| `game_hide_scope` | `"same_monitor"`, `"any_monitor"`, `"disabled"` | When fullscreen apps suppress the overlay. |
| `game_process_allowlist` / `game_process_denylist` | `string[]` (process `.exe` names) | Override fullscreen auto-hide behavior per process. |
| `privacy_heuristics_enabled` | `bool` | Auto-enable Privacy Mode on password/credential managers. |
| `capture_stage_enabled` | `bool` | Open the non-topmost OBS Capture Stage window. |
| `chroma_key_color` | `[r, g, b]` | Backdrop color for OBS Capture Stage. |
| `hotkeys` | `{ toggle_click_through, toggle_privacy, open_designer }` | Global hotkeys supporting `Ctrl`/`Alt`/`Shift` + `A–Z` or `0–9` (e.g. `"Ctrl+Alt+L"`). |

---

## Architecture

| Crate / Binary | Role | Dependencies |
| :--- | :--- | :--- |
| [`crates/pet-core`](crates/pet-core) | Pure-Rust simulation, 2.5D rig projection, 65% cat-facing keymap, 4-stage pacing (`60/24/12/0 FPS`), privacy state machine, 15 presets, versioned schemas | `serde`, `serde_json` *(zero OS/GUI deps)* |
| [`crates/pet-render`](crates/pet-render) | Pure-Rust 8-pass 2.5D vector renderer (`tiny-skia`), static desk/keyboard sprite caching, `Mask` coat markings, contrast-adaptive rim outlines, embedded geometric keycap font | `pet-core`, `tiny-skia` *(zero OS/GUI deps)* |
| [`crates/cat-overlay`](crates/cat-overlay) | Resident Windows overlay (`cat-overlay.exe`): dirty-rect layered compositing, waitable-timer pacing, dedicated `HWND_MESSAGE` Raw Input thread, multi-monitor positioning, fullscreen auto-hide, OBS Capture Stage, tray shell, SID-locked Named Pipe server | `pet-core`, `pet-render`, `windows` *(zero GPU/UIA DLLs)* |
| [`crates/cat-designer`](crates/cat-designer) | Ephemeral Windows GUI (`cat-designer.exe`): CPU-rendered `egui` + embedded `pet-render` preview over Named Pipe IPC (`0 MB` when closed; offline edit fallback) | `pet-core`, `pet-render`, `egui`, `windows` *(zero GPU DLLs)* |

---

## Building from Source

### Prerequisites (Windows)
- **Rust `1.95+`** — either the default **MSVC** toolchain (the manifest is embedded by the linker) or a **GNU / GNU-LLVM** toolchain with **MinGW-w64 / LLVM-MinGW `windres`** on `PATH` *(used by `build.rs` to embed the `PerMonitorV2` + `asInvoker` `app.manifest` into both binaries)*

```powershell
# Optional: ensure Rust GNU toolchain & windres are on PATH
rustup default stable-x86_64-pc-windows-gnu

# Run workspace tests: unit tests, golden-image regression check (crates/pet-render/tests/golden),
# and inspection PNGs exported to %TEMP%\desktop_cat_golden
cargo test --workspace

# After an intentional visual change, refresh the goldens (diffs land in target\golden-diff)
$env:UPDATE_GOLDEN = 1; cargo test -p pet-render --test golden; Remove-Item Env:UPDATE_GOLDEN

# Render-cost budget check (release)
cargo test --release -p pet-render --test golden -- --ignored --nocapture

# Build optimized release binaries (both .exe files must stay in the same folder)
cargo build --release --workspace

# Launch the resident overlay
Start-Process .\target\release\cat-overlay.exe
```

On non-Windows hosts (Linux/macOS), the pure-Rust core and renderer crates can still be built and tested directly:

```sh
cargo test -p pet-core -p pet-render
```

To regenerate the README screenshots: `cargo run -p pet-render --example screenshots --release`, then `python docs/screenshots/compose.py`.

---

## Releases & Packaging

Tagging `vX.Y.Z` runs [`.github/workflows/release.yml`](.github/workflows/release.yml): tests, release build, optional Authenticode signing (when the `SIGN_CERT_PFX_BASE64` / `SIGN_CERT_PASSWORD` secrets exist), zip + SHA256, and a draft GitHub Release. winget and Scoop manifest templates live in [`packaging/`](packaging/README.md).

---

## License

MIT — see [LICENSE](LICENSE).
