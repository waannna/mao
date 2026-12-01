# māo - AI Desktop Companion

## Product Concept

**māo** (mao) is a native Windows desktop application that displays an original 2D pixel art character on the desktop. The character moves, follows the cursor, reacts to user activity, has its own personality, and can communicate using AI (both online via OpenAI-compatible APIs and locally via Ollama).

## Target Platform

- Windows 10 (1909+)
- Windows 11
- Native EXE/MSI installer
- Runs directly on desktop without browser

## Technology Stack

| Layer | Technology |
|-------|------------|
| Desktop Framework | Tauri 2 |
| Frontend Framework | Vue 3 (Composition API) |
| Frontend Language | JavaScript (ESM) |
| Native Backend | Rust |
| Package Manager | pnpm |
| Local Storage | SQLite (via `rusqlite` / `sql.js`) |
| Character Animation | PNG Spritesheet |
| Online AI | OpenAI-compatible API |
| Local AI | Ollama |

## Core Features

1. **Transparent Desktop Window** - Borderless, click-through capable, always-on-top optional
2. **Pixel Character Engine** - Spritesheet-based animation system with state machine
3. **Cursor & Interaction Engine** - Follows cursor, reacts to clicks, idle detection, screen zones
4. **AI Engine** - Dual backend (online API + local Ollama) with streaming responses
5. **Personality & Memory** - Persistent character traits, conversation history, learned preferences
6. **Coding Companion** - IDE integration, code awareness, context-aware suggestions
7. **Settings & Customization** - Theme, behavior, API keys, character variants
8. **Secure Distribution** - Signed MSI/EXE, auto-update, no browser dependency

## Design Principles

- **Modular Architecture** - Clear separation between Tauri commands, Rust core, Vue frontend
- **Lightweight** - Minimal memory footprint (<100MB idle), GPU-accelerated rendering
- **Secure** - No hardcoded secrets, encrypted local storage, capability-based permissions
- **Extensible** - Plugin-ready trait system for behaviors, personalities, integrations
- **Native Feel** - No Electron/WebView overhead for core character rendering
- **Offline-First** - Full functionality with local Ollama, no required internet

## Project Structure (Planned)

```
mao/
├── src/                    # Vue 3 frontend
│   ├── components/         # Reusable UI components
│   ├── composables/        # Vue composables (state, logic)
│   ├── views/              # Page-level components
│   ├── styles/             # Global styles, variables
│   └── main.js             # App entry
├── src-tauri/              # Rust backend
│   ├── src/
│   │   ├── main.rs         # Tauri entry point
│   │   ├── commands/       # Tauri command handlers
│   │   ├── character/      # Character engine (animation, state)
│   │   ├── ai/             # AI engine (API, Ollama, streaming)
│   │   ├── memory/         # Personality, memory, SQLite
│   │   ├── interaction/    # Cursor tracking, screen zones
│   │   ├── settings/       # Configuration management
│   │   └── utils/          # Shared utilities
│   ├── Cargo.toml
│   └── tauri.conf.json
├── assets/                 # Static assets
│   ├── sprites/            # Character spritesheets
│   └── icons/              # App icons
├── docs/                   # Documentation
│   ├── PROJECT_OVERVIEW.md
│   ├── SYSTEM_ARCHITECTURE.md
│   ├── ROADMAP.md
│   └── DATABASE_DESIGN.md
├── package.json
├── pnpm-lock.yaml
├── vite.config.js
└── README.md
```