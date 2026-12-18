# World Geopolitics

A fast, low-RAM, standalone modern-world geopolitics grand-strategy game built with **Tauri 2 (Rust + WebView2)**, **SQLite**, **React 19 + TypeScript**, and **MapLibre GL**.

- **100% playable offline with zero API keys** — all diplomacy, economy, trade, internal politics, technology, and warfare run on a native deterministic Rust engine.
- **3-Tier Detailed Economy (22 goods)** — Extraction → Manufacturing → Modern Services using flat typed arrays (`< 1 MB` simulation RAM).
- **Real-World Social Strata (Pops) & EU4/EU5 Institutions** — Country-specific demographic divisions (e.g., caste/minority/urban-rural in India) paired with institutional estates (`military`, `business`, `bureaucracy`, `traditional`) driving emergent protests, strikes, separatism, and coups.
- **Trade, Tariffs, Sanctions & Maritime Chokepoints** — Hormuz, Suez, Malacca, Bab-el-Mandeb, Panama, Turkish Straits, and Gibraltar directly hooked into naval blockade pressure.
- **Modern Warfare & 6-Branch Tech Tree** — Infantry, armor, artillery, air wings, drones/EW, naval fleets, and strategic deterrence fed by real `arms`, `refined_fuel`, and `semiconductors` production.
- **Rostra (Built-In Small Local AI)** — Optional bundled fine-tuned quantized GGUF model (LoRA pipeline in `training/`) for AI-perspective posts, replies, and breaking headlines. No voice/TTS/STT required, auto-unloads when idle.

## Quick Start

### Prerequisites
- Rust (`rustc` / `cargo`)
- Node.js `>= 20`
- Tauri CLI (`npm install` includes `@tauri-apps/cli`)

### Run Rust simulation tests & benchmark
```bash
cd src-tauri
cargo test
```

### Run frontend dev / build
```bash
npm install
npm run build
```

### Run Tauri desktop app (Windows)
```bash
npm run tauri dev
```

### Fine-tune the Rostra posting model (optional)
See [`training/README.md`](training/README.md) for the LoRA fine-tuning dataset format and GGUF export pipeline.

## Credits & License

This project is an independent standalone game inspired by and originally built on concepts and licensing foundations from **[Open Historia](https://github.com/Open-Historia/open-historia)** (AGPL-3.0-or-later). Full credit goes to the Open Historia authors and contributors.

Licensed under **GNU Affero General Public License v3.0 or later (AGPL-3.0-or-later)** — see [`LICENSE`](LICENSE).
