-- Initial database schema for māo

-- Settings table
CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    scope TEXT NOT NULL DEFAULT 'global',
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_settings_scope ON settings(scope);

-- Setting key-value for nested settings
CREATE TABLE IF NOT EXISTS setting_key_value (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    settings_key TEXT NOT NULL REFERENCES settings(key) ON DELETE CASCADE,
    sub_key TEXT NOT NULL,
    value TEXT NOT NULL,
    value_type TEXT NOT NULL,
    UNIQUE(settings_key, sub_key)
);

-- Personality table
CREATE TABLE IF NOT EXISTS personality (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    version TEXT NOT NULL DEFAULT '1.0',
    openness REAL NOT NULL DEFAULT 0.5,
    conscientiousness REAL NOT NULL DEFAULT 0.5,
    extraversion REAL NOT NULL DEFAULT 0.5,
    agreeableness REAL NOT NULL DEFAULT 0.5,
    neuroticism REAL NOT NULL DEFAULT 0.5,
    curiosity REAL NOT NULL DEFAULT 0.5,
    playfulness REAL NOT NULL DEFAULT 0.5,
    loyalty REAL NOT NULL DEFAULT 0.5,
    verbosity REAL NOT NULL DEFAULT 0.5,
    formality REAL NOT NULL DEFAULT 0.5,
    emoji_usage REAL NOT NULL DEFAULT 0.5,
    system_prompt_template TEXT,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    is_active BOOLEAN NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_personality_active ON personality(is_active);

-- Personality traits (extensible)
CREATE TABLE IF NOT EXISTS personality_trait (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    personality_id INTEGER NOT NULL REFERENCES personality(id) ON DELETE CASCADE,
    trait_key TEXT NOT NULL,
    value REAL NOT NULL,
    description TEXT,
    UNIQUE(personality_id, trait_key)
);

-- Personality quirks
CREATE TABLE IF NOT EXISTS personality_quirk (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    personality_id INTEGER NOT NULL REFERENCES personality(id) ON DELETE CASCADE,
    quirk_id TEXT NOT NULL,
    trigger TEXT NOT NULL,
    response_template TEXT NOT NULL,
    weight REAL NOT NULL DEFAULT 1.0,
    enabled BOOLEAN NOT NULL DEFAULT 1
);

-- Personality speech patterns
CREATE TABLE IF NOT EXISTS personality_speech_pattern (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    personality_id INTEGER NOT NULL REFERENCES personality(id) ON DELETE CASCADE,
    pattern_type TEXT NOT NULL,
    pattern_value TEXT NOT NULL,
    frequency REAL NOT NULL DEFAULT 0.3
);

-- Conversations
CREATE TABLE IF NOT EXISTS conversation (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    uuid TEXT NOT NULL UNIQUE,
    personality_id INTEGER NOT NULL REFERENCES personality(id),
    provider_id TEXT NOT NULL,
    model_name TEXT NOT NULL,
    title TEXT,
    message_count INTEGER NOT NULL DEFAULT 0,
    total_tokens INTEGER NOT NULL DEFAULT 0,
    started_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    ended_at DATETIME,
    is_archived BOOLEAN NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_conversation_personality ON conversation(personality_id);
CREATE INDEX IF NOT EXISTS idx_conversation_updated ON conversation(updated_at DESC);
CREATE INDEX IF NOT EXISTS idx_conversation_archived ON conversation(is_archived);

-- Messages
CREATE TABLE IF NOT EXISTS message (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    conversation_id INTEGER NOT NULL REFERENCES conversation(id) ON DELETE CASCADE,
    role TEXT NOT NULL,
    content TEXT,
    reasoning TEXT,
    token_count INTEGER NOT NULL DEFAULT 0,
    sequence INTEGER NOT NULL,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    metadata_json TEXT
);

CREATE INDEX IF NOT EXISTS idx_message_conversation ON message(conversation_id, sequence);
CREATE INDEX IF NOT EXISTS idx_message_role ON message(role);

-- Message tool calls
CREATE TABLE IF NOT EXISTS message_tool_call (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    message_id INTEGER NOT NULL REFERENCES message(id) ON DELETE CASCADE,
    tool_name TEXT NOT NULL,
    arguments_json TEXT NOT NULL,
    result_json TEXT,
    is_error BOOLEAN NOT NULL DEFAULT 0
);

-- Message reactions
CREATE TABLE IF NOT EXISTS message_reaction (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    message_id INTEGER NOT NULL REFERENCES message(id) ON DELETE CASCADE,
    reaction_type TEXT NOT NULL,
    payload_json TEXT NOT NULL
);

-- Facts (semantic memory)
CREATE TABLE IF NOT EXISTS fact (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    subject TEXT NOT NULL,
    predicate TEXT NOT NULL,
    object TEXT NOT NULL,
    confidence REAL NOT NULL DEFAULT 0.5,
    source_conversation_id INTEGER REFERENCES conversation(id) ON DELETE SET NULL,
    access_count INTEGER NOT NULL DEFAULT 0,
    learned_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_accessed DATETIME,
    is_verified BOOLEAN NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_fact_subject ON fact(subject);
CREATE INDEX IF NOT EXISTS idx_fact_predicate ON fact(predicate);
CREATE INDEX IF NOT EXISTS idx_fact_confidence ON fact(confidence DESC);
CREATE UNIQUE INDEX IF NOT EXISTS idx_fact_unique ON fact(subject, predicate, object);

-- Fact tags
CREATE TABLE IF NOT EXISTS fact_tag (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    fact_id INTEGER NOT NULL REFERENCES fact(id) ON DELETE CASCADE,
    tag TEXT NOT NULL,
    UNIQUE(fact_id, tag)
);

-- Preferences
CREATE TABLE IF NOT EXISTS preference (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    category TEXT NOT NULL,
    key TEXT NOT NULL,
    value_json TEXT NOT NULL,
    strength REAL NOT NULL DEFAULT 0.5,
    source_conversation_id INTEGER REFERENCES conversation(id) ON DELETE SET NULL,
    fact_id INTEGER REFERENCES fact(id) ON DELETE SET NULL,
    learned_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(category, key)
);

CREATE INDEX IF NOT EXISTS idx_preference_category ON preference(category);

-- Mood log
CREATE TABLE IF NOT EXISTS mood_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    personality_id INTEGER NOT NULL REFERENCES personality(id) ON DELETE CASCADE,
    conversation_id INTEGER REFERENCES conversation(id) ON DELETE SET NULL,
    valence REAL NOT NULL,
    arousal REAL NOT NULL,
    trigger_event TEXT,
    timestamp DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_mood_personality_time ON mood_log(personality_id, timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_mood_conversation ON mood_log(conversation_id);

-- Character packs
CREATE TABLE IF NOT EXISTS character_pack (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    pack_id TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    version TEXT NOT NULL,
    author TEXT,
    description TEXT,
    manifest_json TEXT NOT NULL,
    installed_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    is_active BOOLEAN NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_character_pack_active ON character_pack(is_active);

-- Character animations
CREATE TABLE IF NOT EXISTS character_animation (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    pack_id INTEGER NOT NULL REFERENCES character_pack(id) ON DELETE CASCADE,
    animation_name TEXT NOT NULL,
    frame_start INTEGER NOT NULL,
    frame_end INTEGER NOT NULL,
    fps REAL NOT NULL,
    loop BOOLEAN NOT NULL DEFAULT 1,
    metadata_json TEXT,
    UNIQUE(pack_id, animation_name)
);

-- Character states
CREATE TABLE IF NOT EXISTS character_state (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    pack_id INTEGER NOT NULL REFERENCES character_pack(id) ON DELETE CASCADE,
    state_name TEXT NOT NULL,
    animation_name TEXT NOT NULL,
    transitions_json TEXT NOT NULL,
    probability REAL NOT NULL DEFAULT 1.0,
    UNIQUE(pack_id, state_name)
);

-- AI Providers
CREATE TABLE IF NOT EXISTS ai_provider (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    provider_id TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    type TEXT NOT NULL,
    config_json TEXT NOT NULL,
    is_enabled BOOLEAN NOT NULL DEFAULT 1,
    last_health_check DATETIME
);

-- AI Model cache
CREATE TABLE IF NOT EXISTS ai_model_cache (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    provider_id INTEGER NOT NULL REFERENCES ai_provider(id) ON DELETE CASCADE,
    model_id TEXT NOT NULL,
    model_name TEXT NOT NULL,
    capabilities_json TEXT,
    cached_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    expires_at DATETIME NOT NULL,
    UNIQUE(provider_id, model_id)
);

CREATE INDEX IF NOT EXISTS idx_ai_model_expires ON ai_model_cache(expires_at);

-- Insert default personality
INSERT OR IGNORE INTO personality (id, name, version, is_active) VALUES (1, 'default', '1.0', 1);