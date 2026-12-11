# Soul Pack Specification

A **Soul** is everything that makes a companion feel like the same familiar
presence across days, devices, and model upgrades.

Language models, ASR engines, and hardware change every year. The Soul lives in
a plain, inspectable local directory owned by the user—so switching from one
brain to another never erases who the companion is or what you have shared.

## Engine vs. personal data

- **In the `rusoul` repository:** only the Soul Pack format, loader, memory
  lifecycle, and original permissively licensed sample templates.
- **On the user's machine (`~/.rusoul/souls/<soul-id>/`):** personal personas,
  authorized voice profile mappings, fillers, and memories. Nothing in this
  directory is ever committed to the repository.

## Directory layout

```text
~/.rusoul/souls/<soul-id>/
├── soul.toml              # Metadata, language, brain preferences, memory policy
├── persona.md             # Identity, speaking cadence, warmth, boundaries, habits
├── voice.toml             # Mood-to-voice mapping for gpt-sovits-rs & filler clips
├── memory/
│   ├── profile.md         # Stable user facts, preferences, shared inside jokes
│   ├── episodes.jsonl     # Append-only timestamped episodic memories with source
│   └── reflections/       # Periodic post-call digests (YYYY-MM-DD.md)
└── cache/
    └── fillers/           # Pre-rendered ultra-short WAV clips ("嗯？", "等一下哦")
```

All user-facing state prefers human-readable Markdown, TOML, and JSONL so the
user can read, diff, edit, back up with Git, or delete any entry with standard
tools. An optional local index (such as SQLite/FTS) may accelerate retrieval as
memories grow, but remains rebuildable from the source files.

## `soul.toml` (example)

```toml
schema_version = 1
id = "companion"
display_name = "Aria"
languages = ["zh", "en"]

[brains]
primary = "gemini-dialogue"
reflex = "local-qwen3-1.7b"        # optional: fast local helper / offline fallback
reflection = "gemini-flash"        # optional: async post-call memory consolidation
specialist = "claude-or-openai"    # optional: deep coding / reasoning delegation

[speech]
max_sentences_per_turn = 3
allow_mood_tags = true
enable_fillers = true
filler_delay_ms = 650

[memory]
enabled = true
auto_reflect_after_call = true
time_awareness = true
```

## `persona.md` — Writing for the ear

A voice companion's persona should optimize for **spoken naturalness**, not
essay formatting:

- **Cadence:** default to 1–3 concise, conversational sentences; avoid bullet
  lists, code fences, or stage-direction paragraphs.
- **Voice consistency:** define how the companion addresses the user, sense of
  humor, level of warmth/teasing, and language switching habits (Mandarin,
  English, or natural code-switching).
- **Honesty:** keep a consistent personality without claiming human biology,
  consciousness, or emotional dependency.

## Expressive voice palette (`voice.toml`)

Because `gpt-sovits-rs` synthesizes speech from local reference profiles
(`voices/<name>/voice.json`), one Soul can map lightweight mood directives to
multiple vocal expressions of the same character:

```toml
default_mood = "neutral"

[moods]
neutral = "mychar_neutral"
gentle = "mychar_gentle"
playful = "mychar_playful"
excited = "mychar_excited"
sleepy = "mychar_sleepy"
serious = "mychar_serious"

[fillers]
thinking = ["cache/fillers/hmm.wav", "cache/fillers/wait_a_sec.wav"]
ack = ["cache/fillers/en.wav"]
```

### Mood directives & Speech Director

When `allow_mood_tags = true`, the primary brain may prefix clauses with a
known bracketed mood tag:

```text
[playful] 你昨天不是说今天要早睡吗？ [gentle] 算了，再陪你聊五分钟。
```

Before anything reaches `gpt-sovits-rs`, the **Speech Director**:

1. Parses `[mood]` tags and resolves them through `voice.toml` (unknown tags
   fall back silently to `default_mood` and are never spoken).
2. Strips hidden reasoning blocks (`<think>...</think>`), Markdown symbols,
   and non-spoken artifacts while preserving valid `gpt-sovits-rs` polyphone
   annotations (`字[pinyin+tone]`) and atomic tokens (numbers, decimals,
   versions).
3. Splits the stream into natural, speakable clauses so sentence `N+1` starts
   synthesizing while sentence `N` is playing.

### Pre-cached micro-fillers

When the primary brain (or a delegated specialist) takes longer than
`filler_delay_ms` to emit its first speakable clause, RuSoul may play one
pre-cached `< 150 ms` filler clip in the companion's own voice (e.g., `"嗯…"`
or `"等我一下哦"`). Fillers are rate-limited so they feel natural rather than
repetitive, and are immediately canceled on barge-in.

## Living memory lifecycle

RuSoul models memory in four lightweight layers instead of dumping raw logs
into every prompt:

1. **Active Call Context (in-memory):** current conversation turns, exact
   interruption points (`[interrupted]`), current local wall-clock time, and
   how long has passed since the last call (time awareness).
2. **Core Profile (`memory/profile.md`):** compact, high-signal facts about the
   user, preferences, ongoing projects, and shared jokes—always visible and
   directly editable by the user.
3. **Episodic Memory (`memory/episodes.jsonl`):** timestamped events and
   notable moments with provenance (`session_id`, `created_at`, `topic`,
   `summary`, `sensitivity`). Relevant recent episodes are retrieved into the
   call opening or mid-call context.
4. **Async Post-Call Reflection (`memory/reflections/`):** after a call ends
   (or during idle time), the configured `reflection` brain reviews the session
   transcript and proposes concise updates—new episodes, follow-up threads for
   next time, or profile edits—without slowing down live conversation.

### User control guarantees

Every Soul supports explicit inspection and modification:

- View what is currently loaded into memory (`/memory`).
- Edit `profile.md` or `persona.md` directly in any text editor.
- Mark a session as **ephemeral / off-the-record** so nothing is persisted.
- Delete individual episodes or wipe a Soul completely with zero remote residue.
