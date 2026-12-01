# māo - System Architecture

## High-Level Architecture

```mermaid
graph TB
    subgraph "Frontend (Vue 3 + JavaScript)"
        UI[UI Components] --> Composables[Composables]
        Composables --> TauriAPI[Tauri API Layer]
    end

    subgraph "IPC Bridge (Tauri 2)"
        TauriAPI <---> Invoke[invoke / listen]
    end

    subgraph "Backend (Rust)"
        Invoke --> Commands[Tauri Commands]
        Commands --> CharEngine[Character Engine]
        Commands --> AIEngine[AI Engine]
        Commands --> Memory[Memory & Personality]
        Commands --> Interaction[Interaction Engine]
        Commands --> Settings[Settings Manager]
        
        CharEngine --> SpriteRenderer[Sprite Renderer]
        AIEngine --> OnlineAPI[Online API Client]
        AIEngine --> LocalOllama[Ollama Client]
        Memory --> SQLite[(SQLite Database)]
        Interaction --> OSHooks[OS Hooks / Windows API]
    end

    subgraph "External"
        OnlineAPI --> OpenAI[OpenAI-compatible API]
        LocalOllama --> Ollama[Ollama Server]
        OSHooks --> Windows[Windows 10/11]
    end

    style UI fill:#1e1e2e,color:#cdd6f4
    style Commands fill:#313244,color:#cdd6f4
    style CharEngine fill:#313244,color:#cdd6f4
    style AIEngine fill:#313244,color:#cdd6f4
    style Memory fill:#313244,color:#cdd6f4
    style SQLite fill:#45475a,color:#cdd6f4
    style Windows fill:#45475a,color:#cdd6f4
```

## Transparent Window Architecture (Windows)

```mermaid
graph LR
    subgraph "Tauri WebView (WebView2)"
        WebView[WebView2 Instance]
        WebView --> Transparent[Transparent Background]
        WebView --> ClickThrough[Click-Through Mode]
        WebView --> AlwaysOnTop[Always on Top]
    end

    subgraph "Character Layer (Rust + Direct2D/Win32)"
        Overlay[Overlay Window HWND]
        Overlay --> WS_EX_LAYERED[WS_EX_LAYERED]
        Overlay --> WS_EX_TRANSPARENT[WS_EX_TRANSPARENT]
        Overlay --> WS_EX_TOPMOST[WS_EX_TOPMOST]
        Overlay --> D2D[Direct2D Rendering]
        D2D --> Sprites[Sprite Animation]
    end

    subgraph "Communication"
        TauriCore[Tauri Core] <---> Overlay[Shared Memory / Channel]
        Overlay --> InputForward[Input Forwarding]
    end

    style WebView fill:#1e1e2e,color:#cdd6f4
    style Overlay fill:#313244,color:#cdd6f4
    style D2D fill:#313244,color:#cdd6f4
```

## Data Flow - Character Animation Loop

```mermaid
sequenceDiagram
    participant User
    participant Frontend as Vue Frontend
    participant IPC as Tauri IPC
    participant CharEngine as Character Engine (Rust)
    participant Renderer as Sprite Renderer
    participant OS as Windows OS

    loop Animation Loop (60 FPS)
        CharEngine->>CharEngine: Update State Machine
        CharEngine->>CharEngine: Calculate Frame (spritesheet)
        CharEngine->>Renderer: Submit Frame Data
        Renderer->>OS: Direct2D Draw Call
        OS-->>User: Display on Desktop
    end

    User->>OS: Mouse Move / Click
    OS->>Interaction: Raw Input / Hook
    Interaction->>CharEngine: Update Target Position
    CharEngine->>CharEngine: Set Walking State
    
    User->>Frontend: Chat Input
    Frontend->>IPC: invoke('ai_chat', {message})
    IPC->>AIEngine: Process Request
    AIEngine->>AIEngine: Stream Response
    AIEngine-->>IPC: Stream Chunks
    IPC-->>Frontend: Event 'ai_chunk'
    Frontend->>User: Display Response
    AIEngine->>Memory: Store Conversation
```

## Module Dependency Graph

```mermaid
graph TD
    subgraph "Rust Crates (Internal Modules)"
        main[main.rs]
        commands[commands/]
        character[character/]
        ai[ai/]
        memory[memory/]
        interaction[interaction/]
        settings[settings/]
        utils[utils/]
    end

    main --> commands
    commands --> character
    commands --> ai
    commands --> memory
    commands --> interaction
    commands --> settings
    commands --> utils
    
    character --> utils
    ai --> utils
    ai --> memory
    memory --> utils
    interaction --> utils
    settings --> utils
    settings --> memory

    subgraph "External Dependencies"
        tauri[tauri]
        rusqlite[rusqlite]
        reqwest[reqwest]
        tokio[tokio]
        serde[serde]
        image[image]
        windows[windows-rs]
        direct2d[direct2d]
    end

    main --> tauri
    commands --> tauri
    character --> direct2d
    character --> windows
    character --> image
    ai --> reqwest
    ai --> tokio
    memory --> rusqlite
    memory --> serde
    interaction --> windows
    settings --> serde
```

## Security Architecture

```mermaid
graph TB
    subgraph "Frontend (Untrusted)"
        UI[UI Components]
    end

    subgraph "IPC Boundary (Capability-Based)"
        Allowlist[Tauri Allowlist]
        Allowlist --> CmdChat[ai_chat]
        Allowlist --> CmdMove[character_move]
        Allowlist --> CmdSettings[settings_*]
        Allowlist --> CmdMemory[memory_*]
        Allowlist -.-> Blocked[blocked: fs, shell, etc.]
    end

    subgraph "Backend (Trusted)"
        Commands[Tauri Commands]
        Commands --> Validation[Input Validation]
        Validation --> Sanitization[Sanitization]
        Sanitization --> Core[Core Logic]
    end

    subgraph "Secrets Management"
        Keyring[OS Keyring / Credential Manager]
        Keyring --> APIKeys[API Keys]
        Keyring --> OllamaConfig[Ollama Config]
        Settings[Settings Manager] --> Keyring
    end

    subgraph "Data Protection"
        SQLite[(SQLite)]
        SQLite --> Encryption[SQLCipher / Transparent Encryption]
        SQLite --> WAL[WAL Mode]
    end

    style UI fill:#1e1e2e,color:#cdd6f4
    style Allowlist fill:#313244,color:#cdd6f4
    style Commands fill:#313244,color:#cdd6f4
    style Keyring fill:#45475a,color:#cdd6f4
    style SQLite fill:#45475a,color:#cdd6f4
```

## Performance Targets

| Metric | Target |
|--------|--------|
| Idle Memory | < 100 MB |
| Idle CPU | < 1% |
| Animation FPS | 60 FPS (vsync) |
| Startup Time | < 2 seconds |
| AI Response Latency (local) | < 500ms first token |
| AI Response Latency (online) | < 2s first token |
| Installer Size | < 50 MB |