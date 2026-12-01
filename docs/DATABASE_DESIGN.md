# māo - Database Design

## Overview

SQLite database for local persistence of personality, memory, conversations, and settings. Uses WAL mode for concurrent access, with optional SQLCipher encryption for sensitive data.

## ERD Diagram

```mermaid
erDiagram
    SETTINGS ||--o{ SETTING_KEY_VALUE : contains
    PERSONALITY ||--o{ PERSONALITY_TRAIT : defines
    PERSONALITY ||--o{ PERSONALITY_QUIRK : has
    PERSONALITY ||--o{ PERSONALITY_SPEECH_PATTERN : uses
    
    CONVERSATION ||--o{ MESSAGE : contains
    CONVERSATION }|--|| PERSONALITY : uses
    CONVERSATION }|--|| AI_PROVIDER : uses
    
    MESSAGE ||--o{ MESSAGE_TOOL_CALL : may_have
    MESSAGE ||--o{ MESSAGE_REACTION : may_have
    
    FACT ||--o{ FACT_TAG : tagged
    FACT }|--|| CONVERSATION : extracted_from
    
    PREFERENCE }|--|| CONVERSATION : learned_from
    PREFERENCE }|--|| FACT : derived_from
    
    MOOD_LOG }|--|| PERSONALITY : belongs_to
    MOOD_LOG }|--|| CONVERSATION : triggered_by
    
    CHARACTER_PACK ||--o{ CHARACTER_ANIMATION : defines
    CHARACTER_PACK ||--o{ CHARACTER_STATE : defines
    
    AI_MODEL_CACHE }|--|| AI_PROVIDER : cached_for

    SETTINGS {
        TEXT key PK
        TEXT value
        TEXT scope
        DATETIME updated_at
    }
    
    SETTING_KEY_VALUE {
        INTEGER id PK
        TEXT settings_key FK
        TEXT sub_key
        TEXT value
        TEXT value_type
    }
    
    PERSONALITY {
        INTEGER id PK
        TEXT name UK
        TEXT version
        REAL openness
        REAL conscientiousness
        REAL extraversion
        REAL agreeableness
        REAL neuroticism
        REAL curiosity
        REAL playfulness
        REAL loyalty
        REAL verbosity
        REAL formality
        REAL emoji_usage
        TEXT system_prompt_template
        DATETIME created_at
        DATETIME updated_at
        BOOLEAN is_active
    }
    
    PERSONALITY_TRAIT {
        INTEGER id PK
        INTEGER personality_id FK
        TEXT trait_key
        REAL value
        TEXT description
    }
    
    PERSONALITY_QUIRK {
        INTEGER id PK
        INTEGER personality_id FK
        TEXT quirk_id
        TEXT trigger
        TEXT response_template
        REAL weight
        BOOLEAN enabled
    }
    
    PERSONALITY_SPEECH_PATTERN {
        INTEGER id PK
        INTEGER personality_id FK
        TEXT pattern_type
        TEXT pattern_value
        REAL frequency
    }
    
    CONVERSATION {
        INTEGER id PK
        TEXT uuid UK
        INTEGER personality_id FK
        TEXT provider_id
        TEXT model_name
        TEXT title
        INTEGER message_count
        INTEGER total_tokens
        DATETIME started_at
        DATETIME updated_at
        DATETIME ended_at
        BOOLEAN is_archived
    }
    
    MESSAGE {
        INTEGER id PK
        INTEGER conversation_id FK
        TEXT role
        TEXT content
        TEXT reasoning
        INTEGER token_count
        INTEGER sequence
        DATETIME created_at
        TEXT metadata_json
    }
    
    MESSAGE_TOOL_CALL {
        INTEGER id PK
        INTEGER message_id FK
        TEXT tool_name
        TEXT arguments_json
        TEXT result_json
        BOOLEAN is_error
    }
    
    MESSAGE_REACTION {
        INTEGER id PK
        INTEGER message_id FK
        TEXT reaction_type
        TEXT payload_json
    }
    
    FACT {
        INTEGER id PK
        TEXT subject
        TEXT predicate
        TEXT object
        REAL confidence
        INTEGER source_conversation_id FK
        INTEGER access_count
        DATETIME learned_at
        DATETIME last_accessed
        BOOLEAN is_verified
    }
    
    FACT_TAG {
        INTEGER id PK
        INTEGER fact_id FK
        TEXT tag
    }
    
    PREFERENCE {
        INTEGER id PK
        TEXT category
        TEXT key
        TEXT value_json
        REAL strength
        INTEGER source_conversation_id FK
        INTEGER fact_id FK
        DATETIME learned_at
        DATETIME updated_at
    }
    
    MOOD_LOG {
        INTEGER id PK
        INTEGER personality_id FK
        INTEGER conversation_id FK
        REAL valence
        REAL arousal
        TEXT trigger_event
        DATETIME timestamp
    }
    
    CHARACTER_PACK {
        INTEGER id PK
        TEXT pack_id UK
        TEXT name
        TEXT version
        TEXT author
        TEXT description
        TEXT manifest_json
        DATETIME installed_at
        BOOLEAN is_active
    }
    
    CHARACTER_ANIMATION {
        INTEGER id PK
        INTEGER pack_id FK
        TEXT animation_name
        INTEGER frame_start
        INTEGER frame_end
        REAL fps
        BOOLEAN loop
        TEXT metadata_json
    }
    
    CHARACTER_STATE {
        INTEGER id PK
        INTEGER pack_id FK
        TEXT state_name
        TEXT animation_name
        TEXT transitions_json
        REAL probability
    }
    
    AI_PROVIDER {
        INTEGER id PK
        TEXT provider_id UK
        TEXT name
        TEXT type
        TEXT config_json
        BOOLEAN is_enabled
        DATETIME last_health_check
    }
    
    AI_MODEL_CACHE {
        INTEGER id PK
        INTEGER provider_id FK
        TEXT model_id
        TEXT model_name
        TEXT capabilities_json
        DATETIME cached_at
        DATETIME expires_at
    }
```

## Table Definitions

### settings
Global application settings (JSON-serialized values).

```sql
CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    scope TEXT NOT NULL DEFAULT 'global', -- 'global', 'character', 'ai', 'interaction'
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_settings_scope ON settings(scope);
```

### setting_key_value
Nested settings for complex objects (avoids JSON blob queries).

```sql
CREATE TABLE setting_key_value (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    settings_key TEXT NOT NULL REFERENCES settings(key) ON DELETE CASCADE,
    sub_key TEXT NOT NULL,
    value TEXT NOT NULL,
    value_type TEXT NOT NULL, -- 'string', 'number', 'boolean', 'json'
    UNIQUE(settings_key, sub_key)
);
```

### personality
Core personality definition (one active at a time).

```sql
CREATE TABLE personality (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    version TEXT NOT NULL DEFAULT '1.0',
    
    -- Big Five (0.0 - 1.0)
    openness REAL NOT NULL DEFAULT 0.5,
    conscientiousness REAL NOT NULL DEFAULT 0.5,
    extraversion REAL NOT NULL DEFAULT 0.5,
    agreeableness REAL NOT NULL DEFAULT 0.5,
    neuroticism REAL NOT NULL DEFAULT 0.5,
    
    -- Custom traits (0.0 - 1.0)
    curiosity REAL NOT NULL DEFAULT 0.5,
    playfulness REAL NOT NULL DEFAULT 0.5,
    loyalty REAL NOT NULL DEFAULT 0.5,
    
    -- Speech patterns (0.0 - 1.0)
    verbosity REAL NOT NULL DEFAULT 0.5,
    formality REAL NOT NULL DEFAULT 0.5,
    emoji_usage REAL NOT NULL DEFAULT 0.5,
    
    system_prompt_template TEXT,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    is_active BOOLEAN NOT NULL DEFAULT 0
);

CREATE INDEX idx_personality_active ON personality(is_active);
```

### personality_trait
Extensible trait system for custom dimensions.

```sql
CREATE TABLE personality_trait (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    personality_id INTEGER NOT NULL REFERENCES personality(id) ON DELETE CASCADE,
    trait_key TEXT NOT NULL,
    value REAL NOT NULL,
    description TEXT,
    UNIQUE(personality_id, trait_key)
);
```

### personality_quirk
Behavioral quirks triggered by events.

```sql
CREATE TABLE personality_quirk (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    personality_id INTEGER NOT NULL REFERENCES personality(id) ON DELETE CASCADE,
    quirk_id TEXT NOT NULL, -- e.g., 'greets_morning', 'hates_mondays'
    trigger TEXT NOT NULL, -- JSON: {type: 'time', hour: 7} or {type: 'event', name: 'code_error'}
    response_template TEXT NOT NULL, -- Template with {variables}
    weight REAL NOT NULL DEFAULT 1.0, -- Probability weight
    enabled BOOLEAN NOT NULL DEFAULT 1
);
```

### personality_speech_pattern
Linguistic patterns for consistent voice.

```sql
CREATE TABLE personality_speech_pattern (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    personality_id INTEGER NOT NULL REFERENCES personality(id) ON DELETE CASCADE,
    pattern_type TEXT NOT NULL, -- 'filler', 'ending', 'greeting', 'farewell', 'thinking'
    pattern_value TEXT NOT NULL, -- e.g., "nya~", "hmm...", "well then"
    frequency REAL NOT NULL DEFAULT 0.3 -- 0.0 - 1.0
);
```

### conversation
Chat sessions with AI.

```sql
CREATE TABLE conversation (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    uuid TEXT NOT NULL UNIQUE, -- For external references
    personality_id INTEGER NOT NULL REFERENCES personality(id),
    provider_id TEXT NOT NULL, -- e.g., 'openai', 'ollama'
    model_name TEXT NOT NULL,
    title TEXT,
    message_count INTEGER NOT NULL DEFAULT 0,
    total_tokens INTEGER NOT NULL DEFAULT 0,
    started_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    ended_at DATETIME,
    is_archived BOOLEAN NOT NULL DEFAULT 0
);

CREATE INDEX idx_conversation_personality ON conversation(personality_id);
CREATE INDEX idx_conversation_updated ON conversation(updated_at DESC);
CREATE INDEX idx_conversation_archived ON conversation(is_archived);
```

### message
Individual messages in a conversation.

```sql
CREATE TABLE message (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    conversation_id INTEGER NOT NULL REFERENCES conversation(id) ON DELETE CASCADE,
    role TEXT NOT NULL, -- 'system', 'user', 'assistant', 'tool'
    content TEXT,
    reasoning TEXT, -- For reasoning models
    token_count INTEGER NOT NULL DEFAULT 0,
    sequence INTEGER NOT NULL, -- Order in conversation
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    metadata_json TEXT -- Model params, tool calls ref, etc.
);

CREATE INDEX idx_message_conversation ON message(conversation_id, sequence);
CREATE INDEX idx_message_role ON message(role);
```

### message_tool_call
Tool/function calls made by assistant.

```sql
CREATE TABLE message_tool_call (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    message_id INTEGER NOT NULL REFERENCES message(id) ON DELETE CASCADE,
    tool_name TEXT NOT NULL,
    arguments_json TEXT NOT NULL,
    result_json TEXT,
    is_error BOOLEAN NOT NULL DEFAULT 0
);
```

### message_reaction
Character reactions to messages (for animation triggers).

```sql
CREATE TABLE message_reaction (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    message_id INTEGER NOT NULL REFERENCES message(id) ON DELETE CASCADE,
    reaction_type TEXT NOT NULL, -- 'animation', 'sound', 'particle', 'mood_change'
    payload_json TEXT NOT NULL -- Animation name, parameters, etc.
);
```

### fact
Semantic knowledge extracted from conversations.

```sql
CREATE TABLE fact (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    subject TEXT NOT NULL, -- e.g., 'user', 'project:mao'
    predicate TEXT NOT NULL, -- e.g., 'likes', 'uses', 'prefers'
    object TEXT NOT NULL, -- e.g., 'rust', 'dark_theme', 'coffee'
    confidence REAL NOT NULL DEFAULT 0.5, -- 0.0 - 1.0
    source_conversation_id INTEGER REFERENCES conversation(id) ON DELETE SET NULL,
    access_count INTEGER NOT NULL DEFAULT 0,
    learned_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_accessed DATETIME,
    is_verified BOOLEAN NOT NULL DEFAULT 0
);

CREATE INDEX idx_fact_subject ON fact(subject);
CREATE INDEX idx_fact_predicate ON fact(predicate);
CREATE INDEX idx_fact_confidence ON fact(confidence DESC);
CREATE UNIQUE INDEX idx_fact_unique ON fact(subject, predicate, object);
```

### fact_tag
Categorization for facts.

```sql
CREATE TABLE fact_tag (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    fact_id INTEGER NOT NULL REFERENCES fact(id) ON DELETE CASCADE,
    tag TEXT NOT NULL,
    UNIQUE(fact_id, tag)
);
```

### preference
User preferences learned implicitly.

```sql
CREATE TABLE preference (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    category TEXT NOT NULL, -- 'ui', 'interaction', 'ai', 'coding', 'schedule'
    key TEXT NOT NULL,
    value_json TEXT NOT NULL,
    strength REAL NOT NULL DEFAULT 0.5, -- Confidence in this preference
    source_conversation_id INTEGER REFERENCES conversation(id) ON DELETE SET NULL,
    fact_id INTEGER REFERENCES fact(id) ON DELETE SET NULL,
    learned_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(category, key)
);

CREATE INDEX idx_preference_category ON preference(category);
```

### mood_log
Mood history for personality evolution.

```sql
CREATE TABLE mood_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    personality_id INTEGER NOT NULL REFERENCES personality(id) ON DELETE CASCADE,
    conversation_id INTEGER REFERENCES conversation(id) ON DELETE SET NULL,
    valence REAL NOT NULL, -- -1.0 (negative) to 1.0 (positive)
    arousal REAL NOT NULL, -- 0.0 (calm) to 1.0 (excited)
    trigger_event TEXT, -- 'user_praise', 'code_error', 'idle_long', 'morning'
    timestamp DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_mood_personality_time ON mood_log(personality_id, timestamp DESC);
CREATE INDEX idx_mood_conversation ON mood_log(conversation_id);
```

### character_pack
Installed character sprite packs.

```sql
CREATE TABLE character_pack (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    pack_id TEXT NOT NULL UNIQUE, -- e.g., 'mao_default', 'mao_winter'
    name TEXT NOT NULL,
    version TEXT NOT NULL,
    author TEXT,
    description TEXT,
    manifest_json TEXT NOT NULL, -- Full manifest for validation
    installed_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    is_active BOOLEAN NOT NULL DEFAULT 0
);

CREATE INDEX idx_character_pack_active ON character_pack(is_active);
```

### character_animation
Animation definitions within a pack.

```sql
CREATE TABLE character_animation (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    pack_id INTEGER NOT NULL REFERENCES character_pack(id) ON DELETE CASCADE,
    animation_name TEXT NOT NULL, -- 'idle', 'walk', 'sleep', 'talk', 'react_happy'
    frame_start INTEGER NOT NULL,
    frame_end INTEGER NOT NULL,
    fps REAL NOT NULL,
    loop BOOLEAN NOT NULL DEFAULT 1,
    metadata_json TEXT, -- easing, priority, sound, etc.
    UNIQUE(pack_id, animation_name)
);
```

### character_state
State machine transitions for character behavior.

```sql
CREATE TABLE character_state (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    pack_id INTEGER NOT NULL REFERENCES character_pack(id) ON DELETE CASCADE,
    state_name TEXT NOT NULL, -- 'idle', 'walking', 'sleeping', 'talking'
    animation_name TEXT NOT NULL REFERENCES character_animation(animation_name),
    transitions_json TEXT NOT NULL, -- {to_state: probability, condition: ...}
    probability REAL NOT NULL DEFAULT 1.0, -- Weight for random selection
    UNIQUE(pack_id, state_name)
);
```

### ai_provider
Configured AI providers.

```sql
CREATE TABLE ai_provider (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    provider_id TEXT NOT NULL UNIQUE, -- 'openai', 'ollama', 'custom'
    name TEXT NOT NULL,
    type TEXT NOT NULL, -- 'openai_compatible', 'ollama'
    config_json TEXT NOT NULL, -- Base URL, auth ref, default model, etc.
    is_enabled BOOLEAN NOT NULL DEFAULT 1,
    last_health_check DATETIME
);
```

### ai_model_cache
Cached model listings from providers.

```sql
CREATE TABLE ai_model_cache (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    provider_id INTEGER NOT NULL REFERENCES ai_provider(id) ON DELETE CASCADE,
    model_id TEXT NOT NULL, -- Provider's model ID
    model_name TEXT NOT NULL, -- Display name
    capabilities_json TEXT, -- {vision: true, tools: true, context: 128000}
    cached_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    expires_at DATETIME NOT NULL,
    UNIQUE(provider_id, model_id)
);

CREATE INDEX idx_ai_model_expires ON ai_model_cache(expires_at);
```

## Database Initialization

```rust
// src-tauri/src/memory/db.rs
pub fn init_db(conn: &Connection) -> Result<()> {
    conn.execute_batch(include_str!("schema.sql"))?;
    
    // Enable WAL mode for concurrent reads
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    
    // Optional: Encryption (SQLCipher)
    // conn.pragma_update(None, "key", env::var("DB_ENCRYPTION_KEY")?)?;
    
    // Run migrations
    migrate(conn)?;
    
    Ok(())
}
```

## Migration Strategy

| Version | Description |
|---------|-------------|
| 1 | Initial schema (all tables above) |
| 2 | Add `reasoning` column to `message` |
| 3 | Add `metadata_json` to `message` |
| 4 | Add `character_pack` tables |
| 5 | Add `ai_provider` and `ai_model_cache` |

Migrations stored as `migrations/V{version}__{description}.sql` and applied sequentially on startup.

## Access Patterns

### Read-Heavy (Optimize with Indexes)
- Current personality traits → `personality` (active)
- Recent conversations → `conversation` (updated_at, archived)
- Conversation messages → `message` (conversation_id, sequence)
- User preferences → `preference` (category)
- Active character pack → `character_pack` (is_active)
- Enabled AI providers → `ai_provider` (is_enabled)

### Write-Heavy (Batch When Possible)
- Message logging → Batch inserts per conversation
- Mood logging → Async channel, periodic flush
- Fact extraction → Background job, not real-time
- Preference learning → Debounced updates

### Transactions Required
- New conversation + first message
- Message + tool calls + reactions
- Fact + tags (atomic)
- Personality switch + settings update

## Privacy & Security

1. **No cloud sync by default** - All data local
2. **Encryption option** - SQLCipher with user-provided passphrase
3. **Selective export** - Export conversations without facts/preferences
4. **Auto-purge** - Configurable retention (default: keep all)
5. **No telemetry** - Unless explicitly opted in
6. **API keys in OS keyring** - Never in database

## Backup Strategy

```rust
pub fn backup_db(source: &Path, dest: &Path) -> Result<()> {
    // Use SQLite backup API for consistent snapshot
    let src = Connection::open(source)?;
    let dst = Connection::open(dest)?;
    src.backup(DatabaseName::Main, &dst, DatabaseName::Main, None)?;
    Ok(())
}
```

- Manual backup via settings UI
- Automatic backup on major version upgrade
- Export to JSON for portability