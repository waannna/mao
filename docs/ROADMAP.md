# māo - Development Roadmap

## Phase Overview

| Phase | Name | Duration | Focus |
|-------|------|----------|-------|
| 1 | Desktop Foundation | 2-3 weeks | Tauri setup, transparent window, basic Rust/Vue structure |
| 2 | Pixel Character Engine | 3-4 weeks | Spritesheet animation, state machine, Direct2D rendering |
| 3 | Cursor & Interaction Engine | 2-3 weeks | Cursor following, screen zones, idle behaviors, physics |
| 4 | AI Engine (API + Ollama) | 3-4 weeks | Dual AI backend, streaming, conversation management |
| 5 | Personality & Memory | 2-3 weeks | Persistent traits, SQLite memory, learning system |
| 6 | Coding Companion Integration | 3-4 weeks | IDE integration, code context, workspace awareness |
| 7 | Settings & Customization | 2-3 weeks | UI settings, themes, character variants, keybindings |
| 8 | Packaging & Distribution | 2-3 weeks | MSI/EXE, signing, auto-update, CI/CD |

**Total Estimated: 19-27 weeks**

---

## Phase 1: Desktop Foundation

### Goals
- Initialize Tauri 2 + Vue 3 project with pnpm
- Create transparent, click-through desktop window
- Establish Rust/Vue communication (IPC)
- Set up development tooling (lint, format, test)
- Configure Windows-specific build settings

### Deliverables
- [ ] `pnpm create tauri-app` with Vue 3 + JavaScript template
- [ ] Transparent WebView2 window (WS_EX_LAYERED + WS_EX_TRANSPARENT)
- [ ] Always-on-top toggle via Tauri config
- [ ] Basic Tauri commands: `ping`, `get_version`, `window_control`
- [ ] Rust module structure: `commands/`, `utils/`, `character/`, `ai/`, `memory/`, `interaction/`, `settings/`
- [ ] ESLint + Prettier + rustfmt + clippy configured
- [ ] GitHub Actions CI: lint, typecheck, build
- [ ] Development scripts: `pnpm dev`, `pnpm build`, `pnpm tauri dev`

### Technical Details

**Window Configuration (tauri.conf.json):**
```json
{
  "windows": [{
    "label": "main",
    "title": "māo",
    "transparent": true,
    "decorations": false,
    "alwaysOnTop": true,
    "skipTaskbar": true,
    "resizable": false,
    "width": 1920,
    "height": 1080,
    "x": 0,
    "y": 0
  }]
}
```

**Rust Window Setup (main.rs):**
```rust
// Windows-specific: WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST
// Use `windows-rs` crate for direct HWND manipulation
// Forward input to WebView when not over character
```

### Risks & Mitigations
| Risk | Mitigation |
|------|------------|
| WebView2 transparency issues | Test early on Win10/Win11; fallback to layered window |
| Click-through not working | Use `WS_EX_TRANSPARENT` + hit-testing via Rust overlay |
| Multi-monitor DPI scaling | Handle `WM_DPICHANGED`; use logical coordinates |

---

## Phase 2: Pixel Character Engine

### Goals
- Load and parse PNG spritesheets
- Implement animation state machine (idle, walk, sleep, react, talk)
- Direct2D hardware-accelerated rendering
- Character positioning and boundary constraints
- Frame-perfect animation timing (60 FPS)

### Deliverables
- [ ] Spritesheet loader (JSON metadata + PNG)
- [ ] Animation state machine with transitions
- [ ] Direct2D renderer with sprite batching
- [ ] Character struct: position, velocity, state, current frame
- [ ] Tauri commands: `character_spawn`, `character_move`, `character_set_state`, `character_get_bounds`
- [ ] Vue component for character preview in settings
- [ ] Default character assets (placeholder spritesheets)

### Technical Details

**Spritesheet Format:**
```
assets/sprites/
├── māo_default/
│   ├── spritesheet.png     # All frames in grid
│   └── meta.json           # Frame definitions, animations
```

**meta.json Example:**
```json
{
  "frameWidth": 64,
  "frameHeight": 64,
  "animations": {
    "idle": { "frames": [0,1,2,3], "fps": 8, "loop": true },
    "walk": { "frames": [4,5,6,7,8,9], "fps": 12, "loop": true },
    "sleep": { "frames": [10,11,12], "fps": 4, "loop": true },
    "react_happy": { "frames": [13,14,15], "fps": 10, "loop": false },
    "react_sad": { "frames": [16,17,18], "fps": 10, "loop": false },
    "talk": { "frames": [19,20,21,22], "fps": 8, "loop": true }
  }
}
```

**State Machine:**
```
IDLE <-> WALK (cursor moving)
IDLE -> SLEEP (idle > 30s)
SLEEP -> IDLE (user activity)
ANY -> REACT_* (event triggered)
ANY -> TALK (AI speaking)
```

### Risks & Mitigations
| Risk | Mitigation |
|------|------------|
| Direct2D not available | Fallback to GDI+ or software rendering |
| Spritesheet memory usage | Stream frames; use texture atlases |
| Animation jitter | Fixed timestep + interpolation |

---

## Phase 3: Cursor & Interaction Engine

### Goals
- Track cursor position globally (low-level hook)
- Character follows cursor with physics (spring/damper)
- Screen zone detection (edges, corners, taskbar, windows)
- Idle detection and autonomous behaviors
- Click/touch reactions

### Deliverables
- [ ] Global mouse hook (Windows `SetWindowsHookEx` WH_MOUSE_LL)
- [ ] Physics-based following (spring constant, damping, max speed)
- [ ] Screen zone mapper (virtual desktop bounds, monitor arrangement)
- [ ] Idle timer (configurable thresholds)
- [ ] Autonomous behaviors: wander, sit, sleep, peek
- [ ] Click reaction: jump, look, speech bubble
- [ ] Tauri commands: `interaction_start_tracking`, `interaction_set_config`, `interaction_get_zones`
- [ ] Vue settings panel for behavior tuning

### Technical Details

**Physics Model:**
```rust
struct FollowPhysics {
    stiffness: f32,      // Spring constant
    damping: f32,        // Damper coefficient
    max_speed: f32,      // Pixels per frame
    arrival_radius: f32, // Stop distance
}
```

**Screen Zones:**
```rust
enum ScreenZone {
    Center,
    LeftEdge, RightEdge,
    TopEdge, BottomEdge,
    CornerTopLeft, CornerTopRight, CornerBottomLeft, CornerBottomRight,
    TaskbarArea,
    WindowTitleBar(WindowId),
}
```

### Risks & Mitigations
| Risk | Mitigation |
|------|------------|
| Hook performance impact | Minimal work in hook; send to channel |
| Multi-monitor coordinate space | Use virtual screen coordinates |
| Antivirus false positives | Sign binary; avoid suspicious patterns |

---

## Phase 4: AI Engine (API + Ollama)

### Goals
- OpenAI-compatible API client (streaming)
- Ollama local client (streaming, model management)
- Unified chat interface with provider abstraction
- Conversation context management
- Tool/function calling support (future)

### Deliverables
- [ ] `AiProvider` trait: `chat_stream`, `list_models`, `health_check`
- [ ] `OpenAiProvider`: HTTP/2, SSE streaming, auth via keyring
- [ ] `OllamaProvider`: Local HTTP, model pull, GPU detection
- [ ] Provider registry with fallback (online -> local)
- [ ] Conversation history (in-memory + persistent)
- [ ] Token counting and context window management
- [ ] Tauri commands: `ai_chat`, `ai_stream`, `ai_list_models`, `ai_set_provider`, `ai_pull_model`
- [ ] Vue chat UI: message list, streaming display, model selector

### Technical Details

**Provider Trait:**
```rust
#[async_trait]
trait AiProvider: Send + Sync {
    async fn chat_stream(&self, req: ChatRequest) -> Result<Stream<ChatChunk>>;
    async fn list_models(&self) -> Result<Vec<ModelInfo>>;
    async fn health_check(&self) -> Result<HealthStatus>;
}

struct ChatRequest {
    messages: Vec<Message>,
    model: String,
    temperature: f32,
    max_tokens: Option<u32>,
    stream: bool,
    tools: Option<Vec<Tool>>,
}
```

**Streaming Response:**
```rust
enum ChatChunk {
    Content(String),
    ToolCall(ToolCall),
    Done(Usage),
    Error(String),
}
```

### Risks & Mitigations
| Risk | Mitigation |
|------|------------|
| Ollama not installed | Detect on startup; guide user to install |
| API key storage | Windows Credential Manager via `keyring` crate |
| Streaming backpressure | Bounded channels; backpressure signals |
| Model context limits | Automatic summarization/truncation |

---

## Phase 5: Personality & Memory

### Goals
- Persistent personality traits (Big Five + custom)
- Long-term memory (SQLite): conversations, facts, preferences
- Short-term working memory (in-context)
- Learning from interactions (implicit preferences)
- Mood system affecting behavior and responses

### Deliverables
- [ ] SQLite schema (see DATABASE_DESIGN.md)
- [ ] `Personality` struct: traits, quirks, speech patterns
- [ ] `MemoryStore`: CRUD for conversations, facts, preferences
- [ ] `MoodEngine`: valence/arousal, decay, event responses
- [ ] Context builder for AI (personality + recent memories + facts)
- [ ] Tauri commands: `memory_get`, `memory_set`, `personality_get`, `personality_update`
- [ ] Vue personality editor (sliders, text fields)

### Technical Details

**Personality Model:**
```rust
struct Personality {
    // Big Five (0.0 - 1.0)
    openness: f32,
    conscientiousness: f32,
    extraversion: f32,
    agreeableness: f32,
    neuroticism: f32,
    
    // Custom
    curiosity: f32,
    playfulness: f32,
    loyalty: f32,
    
    // Speech
    verbosity: f32,
    formality: f32,
    emoji_usage: f32,
    
    // Quirks (weighted list)
    quirks: Vec<Quirk>,
}
```

**Memory Types:**
| Type | TTL | Storage |
|------|-----|---------|
| Working Memory | Session | In-memory |
| Episodic (conversations) | Forever | SQLite |
| Semantic (facts) | Forever | SQLite |
| Procedural (preferences) | Forever | SQLite |
| Emotional (mood history) | 30 days | SQLite |

### Risks & Mitigations
| Risk | Mitigation |
|------|------------|
| Memory bloat | Pruning policies; summarization |
| Privacy concerns | Local-only; export/delete controls |
| Context overflow | Token budget; priority-based inclusion |

---

## Phase 6: Coding Companion Integration

### Goals
- Detect active IDE (VS Code, JetBrains, Neovim, etc.)
- Extract workspace context (open files, git status, language)
- Code-aware chat (explain, refactor, debug, generate)
- Inline suggestions via overlay (future)
- Language server integration (LSP)

### Deliverables
- [ ] IDE detector (process + window title + IPC)
- [ ] Workspace context provider (files, symbols, git)
- [ ] Code tools: `explain`, `refactor`, `debug`, `test`, `document`
- [ ] Context-aware system prompt injection
- [ ] Tauri commands: `coding_get_context`, `coding_explain`, `coding_refactor`
- [ ] Vue coding panel (sidebar in chat UI)
- [ ] Optional: LSP client for real-time diagnostics

### Technical Details

**IDE Detection:**
```rust
enum IdeType {
    VSCode,
    VSCodeInsiders,
    JetBrains(String),  // IntelliJ, PyCharm, etc.
    Neovim,
    Zed,
    Unknown,
}

struct WorkspaceContext {
    ide: IdeType,
    root_path: PathBuf,
    open_files: Vec<FileContext>,
    git_status: GitStatus,
    language: String,
    cursor_position: Option<Position>,
}
```

**Context Injection:**
```rust
fn build_coding_prompt(base: &str, ctx: &WorkspaceContext) -> String {
    format!(
        "{}\n\n--- WORKSPACE CONTEXT ---\nProject: {}\nLanguage: {}\nOpen files: {}\nGit: {}\nCursor: {:?}",
        base, ctx.root_path.display(), ctx.language,
        ctx.open_files.len(), ctx.git_status.branch, ctx.cursor_position
    )
}
```

### Risks & Mitigations
| Risk | Mitigation |
|------|------------|
| IDE API changes | Version detection; graceful degradation |
| Large workspace context | File filtering; relevance scoring |
| Permission issues | Request access; fallback to manual paste |

---

## Phase 7: Settings & Customization

### Goals
- Comprehensive settings UI (Vue + Tailwind/UnoCSS)
- Theme system (dark/light/custom, CSS variables)
- Character variants (spritesheet packs)
- Keybindings and behavior presets
- Import/export configuration
- Auto-update configuration

### Deliverables
- [ ] Settings store (Rust: `SettingsManager` + SQLite/JSON)
- [ ] Theme engine (CSS custom properties + Tauri theme API)
- [ ] Character pack loader (manifest + validation)
- [ ] Keybinding manager (global + local)
- [ ] Presets: "Minimal", "Chatty", "Coding Buddy", "Quiet"
- [ ] Tauri commands: `settings_get`, `settings_set`, `settings_export`, `settings_import`, `theme_list`, `character_pack_install`
- [ ] Vue settings views: General, Character, AI, Interaction, Coding, Advanced

### Technical Details

**Settings Schema:**
```rust
struct Settings {
    general: GeneralSettings,
    character: CharacterSettings,
    ai: AiSettings,
    interaction: InteractionSettings,
    coding: CodingSettings,
    advanced: AdvancedSettings,
}

struct GeneralSettings {
    auto_start: bool,
    start_minimized: bool,
    check_updates: bool,
    language: String,
    theme: ThemeMode,
}
```

**Theme System:**
```css
:root {
  --mao-bg: #1e1e2e;
  --mao-fg: #cdd6f4;
  --mao-accent: #89b4fa;
  --mao-panel: #313244;
  --mao-border: #45475a;
}
[data-theme="light"] { ... }
[data-theme="custom"] { ... }
```

### Risks & Mitigations
| Risk | Mitigation |
|------|------------|
| Settings migration | Versioned schema; automatic migration |
| Theme flash on load | Inline critical CSS; Tauri `theme` API |
| Character pack security | Sandbox validation; signature verification |

---

## Phase 8: Packaging & Distribution

### Goals
- Signed MSI installer (WiX or Tauri bundler)
- Portable EXE option
- Code signing certificate (EV preferred)
- Auto-update (Tauri updater + GitHub Releases)
- CI/CD pipeline (GitHub Actions)
- Telemetry opt-in (privacy-first)
- Windows Store package (optional)

### Deliverables
- [ ] `tauri.conf.json` bundle config (MSI, EXE, NSIS)
- [ ] WiX template for custom MSI (per-machine install, shortcuts)
- [ ] Code signing workflow (Azure Key Vault / GitHub Secrets)
- [ ] GitHub Actions: build matrix (x64, arm64), sign, upload artifacts
- [ ] Tauri updater config (GitHub Releases endpoint)
- [ ] Installer branding (banner, dialog, license)
- [ ] Uninstaller cleanup (registry, app data, shortcuts)
- [ ] Documentation: install guide, troubleshooting, FAQ

### Technical Details

**Bundle Config:**
```json
{
  "bundle": {
    "active": true,
    "targets": ["msi", "nsis", "exe"],
    "identifier": "com.mao.desktop",
    "icon": ["assets/icons/icon.ico"],
    "windows": {
      "certificateThumbprint": "ENV:CERT_THUMBPRINT",
      "digestAlgorithm": "sha256",
      "timestampUrl": "http://timestamp.digicert.com",
      "webviewInstallMode": "downloadBootstrapper"
    },
    "nsis": {
      "installerIcon": "assets/icons/icon.ico",
      "uninstallerIcon": "assets/icons/icon.ico",
      "licenseFile": "LICENSE",
      "headerImage": "assets/nsis-header.bmp"
    }
  }
}
```

**Auto-Update:**
```json
{
  "updater": {
    "active": true,
    "endpoints": ["https://github.com/{owner}/{repo}/releases/latest/download/{{target}}/{{current_version}}"],
    "dialog": true,
    "pubkey": "ENV:UPDATER_PUBKEY"
  }
}
```

### Risks & Mitigations
| Risk | Mitigation |
|------|------------|
| SmartScreen warning | EV certificate; reputation building |
| WebView2 bootstrapper size | Include fixed version; offline installer |
| Arm64 compatibility | Test on Arm64; separate artifacts |
| Update reliability | Staged rollout; delta updates |

---

## Milestone Summary

| Milestone | Target Week | Criteria |
|-----------|-------------|----------|
| M1: Running Transparent Window | 3 | Tauri app shows transparent overlay on desktop |
| M2: Animated Character | 7 | Pixel character walks, idles, sleeps on desktop |
| M3: Interactive Character | 10 | Follows cursor, reacts to clicks, autonomous behaviors |
| M4: AI Chat Working | 14 | Online + local AI chat with streaming |
| M5: Persistent Personality | 17 | Remembers conversations, shows consistent traits |
| M6: Coding Companion | 21 | Detects IDE, provides code-aware responses |
| M7: Full Settings UI | 24 | All settings configurable via UI |
| M8: Signed Installer | 27 | MSI installs, auto-updates, passes SmartScreen |

---

## Resource Requirements

### Development Environment
- Windows 10/11 (primary)
- Node.js 20+ (LTS)
- pnpm 9+
- Rust 1.78+ (stable)
- Visual Studio 2022 Build Tools (C++ workload)
- WebView2 Runtime (Evergreen)
- Git, GitHub CLI

### External Dependencies
| Dependency | Purpose | License |
|------------|---------|---------|
| Tauri 2 | Desktop framework | MIT |
| Vue 3 | Frontend framework | MIT |
| windows-rs | Windows API bindings | MIT |
| direct2d | Hardware rendering | MIT |
| rusqlite | SQLite bindings | MIT |
| reqwest | HTTP client | MIT |
| tokio | Async runtime | MIT |
| serde | Serialization | MIT |
| image | Image loading | MIT |
| keyring | Credential storage | MIT |

### Asset Creation
- Pixel artist for character spritesheets (4-8 directions × 6-8 animations)
- UI/UX designer for settings panels
- Technical writer for documentation

---

## Success Metrics

| Metric | Target |
|--------|--------|
| Installer size | < 50 MB |
| Idle RAM | < 100 MB |
| Idle CPU | < 1% |
| Startup time | < 2 s |
| Animation FPS | 60 (vsynced) |
| AI first token (local) | < 500 ms |
| AI first token (online) | < 2 s |
| Crash rate | < 0.1% |
| User retention (7-day) | > 40% |