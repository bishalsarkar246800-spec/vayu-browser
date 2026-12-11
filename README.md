<div align="center">

<img src="assets/brand/vayu/vayu-logo.png" width="128" height="128" alt="Vayu Browser App Icon" />

# Vayu Browser

<p align="center">
  <a href="https://github.com/bishalsarkar246800-spec/vayu-browser/releases/latest">
    <img src="https://img.shields.io/badge/Download%20for%20macOS-Apple%20Silicon%20(.dmg)-28594E?style=for-the-badge&logo=apple&logoColor=F7F3E8" alt="Download Vayu for macOS (Apple Silicon .dmg)" />
  </a>
</p>

**Install:** Download `Vayu-macOS-AppleSilicon.dmg` from [GitHub Releases](https://github.com/bishalsarkar246800-spec/vayu-browser/releases/latest) → Open `.dmg` → Drag **Vayu** to **Applications**.

**Native macOS Liquid Glass browser built with Rust, GPUI, and Chromium.**  
*Painterly themes, time-adaptive Touch Grass New Tab Canvas, zero-telemetry AI Page Assistant, and Apple Silicon performance.*

[![Rust](https://img.shields.io/badge/Rust-2024%20Edition-000000?style=flat&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![GPUI](https://img.shields.io/badge/UI-GPUI%20%2B%20Metal-FF6B35?style=flat&logo=apple&logoColor=white)](#tech-stack--architecture)
[![Platform](https://img.shields.io/badge/macOS-14.0%2B%20(Apple%20Silicon)-000000?style=flat&logo=apple&logoColor=white)](#getting-started--local-setup)
[![TypeScript](https://img.shields.io/badge/TypeScript-5.9-3178C6?style=flat&logo=typescript&logoColor=white)](https://www.typescriptlang.org/)
[![License](https://img.shields.io/badge/License-GPL--3.0%20%2F%20Apache--2.0-blue?style=flat)](LICENSE)
[![Status](https://img.shields.io/badge/Status-Active%20Development-10B981?style=flat)](#)

</div>

---

## Overview & Key Features

**Vayu Browser** is a macOS-first Chromium + GPUI browser built on upstream **Ardia / ArdiaCore**, combining hardware-accelerated Rust UI rendering with native macOS Liquid Glass aesthetics and local-first privacy.

- **macOS Liquid Glass & Painterly Themes:** Native GPUI frosted glass chrome with specular rim highlights, the **Vayu Impasto** light palette (`#F7F3E8`, `#6E8B57`, `#28594E`, `#E5B54F`, `#B5CEDB`), and **Liquid Glass Obsidian** dark mode.
- **Time-Adaptive "Touch Grass" New Tab Canvas & Vayu Hub:** Dynamic painterly sky backdrops that shift with local macOS time (**Morning Mist**, **Warm Daylight**, **Golden Sunset**, **Twilight Dusk**), paired with quick-pinned workspaces, persistent local Scratchpad notes, and session metrics.
- **Zero-Telemetry AI Page Assistant (`Cmd+Shift+A`):** Translucent Liquid Glass right-side drawer that extracts active page context and connects to a local `.env` `GEMINI_API_KEY` or local OpenAI-compatible / Ollama endpoint with zero external telemetry.
- **Privacy & Memory Shield:** Built-in tracker blocking, low-overhead Chromium engine integration, and Apple Silicon memory tuning.
- **Multi-Workspace Architecture:** Rust Cargo workspace (`crates/`) paired with a `pnpm` + Turborepo TypeScript monorepo (`apps/`, `packages/`).

---

## Tech Stack & Architecture

| Layer | Technologies |
| :--- | :--- |
| **Native UI & Rendering** | Rust (2024 Edition), GPUI (`third_party/gpui`), Metal, Swift, Objective-C++ |
| **Browser Engine** | Chromium / ArdiaCore (`engine/`, `crates/ardia-engine`) |
| **Core Rust Crates** | `ardia-app`, `ardia-app-host`, `ardia-ui`, `ardia-theme`, `ardia-state`, `ardia-profile`, `ardia-shell`, `ardia-telemetry` |
| **Web & Tooling Monorepo** | TypeScript (`~5.9`), Node.js (`>=24`), `pnpm@12`, Turborepo, esbuild |

---

## Project Structure

```text
vayu-browser/
├── apps/                  # Browser shell, web site, and app targets
├── assets/                # Brand icons and visual resources
├── crates/                # Rust workspace crates (GPUI UI, themes, state, engine, shell)
│   ├── ardia-app/
│   ├── ardia-app-host/
│   ├── ardia-engine/
│   ├── ardia-profile/
│   ├── ardia-shell/
│   ├── ardia-state/
│   ├── ardia-telemetry/
│   ├── ardia-theme/
│   └── ardia-ui/
├── engine/                # Chromium / ArdiaCore engine bridge and tests
├── packages/              # Shared TypeScript & core-rs packages
├── scripts/               # Build, release, and developer automation scripts
├── third_party/gpui/      # Vendored GPUI rendering framework (macOS/Linux/Windows)
├── Cargo.toml             # Rust workspace manifest (v0.3.0)
├── package.json           # pnpm + Turborepo workspace configuration
└── version.env            # Version metadata (min macOS 14.0)
```

---

## Getting Started / Local Setup

### Prerequisites
- **macOS 14.0+** (Apple Silicon recommended) with Xcode Command Line Tools
- **Rust toolchain** (configured via `rust-toolchain.toml`)
- **Node.js `>=24`** and **`pnpm@12.21.0`**

### Clone & Install

```bash
git clone https://github.com/bishalsarkar246800-spec/vayu-browser.git
cd vayu-browser
pnpm install
```

### Build & Run Tests

```bash
# Build all workspace packages via Turborepo
pnpm run build

# Run TypeScript typechecks
pnpm run typecheck

# Run full test suite (Turborepo + root Node tests)
pnpm run test

# Check / build Rust GPUI crates
cargo check --workspace
```

---

## License

Copyright (c) 2026 **Bishal Sarkar**. Built on upstream **Ardia / ArdiaCore** and licensed under [GPL-3.0](LICENSE) and [Apache-2.0](LICENSE.Apache-2.0) (see [NOTICE](NOTICE)).

---

## Author

**Bishal Sarkar**  
GitHub: [@bishalsarkar246800-spec](https://github.com/bishalsarkar246800-spec)
