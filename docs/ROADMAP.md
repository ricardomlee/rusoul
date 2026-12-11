# Roadmap

The roadmap is ordered by **shortest path to a real, natural voice call** with
your chosen voice and Soul—deferring heavy tool frameworks and `audire`
protocol changes until the core companion experience feels genuinely alive.

## M0 — Foundation & Design

- [x] Define mission, principles, and component boundaries.
- [x] Establish a buildable Rust crate and project conventions.
- [x] Document the companion blueprint (`VISION`, `ARCHITECTURE`, `MODELS`,
  `SOUL`, `INTERACTION`, `VOICE_PIPELINE`).

## M1 — First End-to-End Voice Turn

- [x] Transcribe one WAV turn through `audire`.
- [x] Define the model-independent `DialogueModel` trait.
- [x] Generate streamed text through quantized Qwen3 in Candle.
- [x] Speak one generated response through `gpt-sovits-rs`.
- [x] Provide a text transcript and clear process errors (`rusoul voice-turn`).

## M2 — Pluggable Brains & Streaming Voice Output

*Goal: connect Gemini (and other brains) to a resident `gpt-sovits-rs` HTTP
server with sentence pipelining and live audio playback.*

- [ ] Add streaming **Gemini** `DialogueModel` adapter (native SSE, optional
  multimodal image input).
- [ ] Add streaming **OpenAI-compatible** `DialogueModel` adapter (covering
  OpenAI, DeepSeek, Ollama, vLLM, etc.) and plan Anthropic adapter.
- [ ] Introduce `brains.toml` configuration and the **Brain Router** (select
  active brain, switch mid-session, no silent fallback).
- [ ] Implement the **Speech Director**: strip `<think>`/Markdown, preserve
  numbers and `字[pinyin+tone]`, split streamed text into natural clauses, and
  parse `[mood]` tags.
- [ ] Implement `GptSovitsHttp` resident sentence-queue adapter (`POST /tts`)
  with real-time audio playback (`cpal`) so you can hold a streaming spoken
  conversation immediately (even from typed input first).

## M3 — Live Call Loop (`rusoul call`)

*Goal: put on headphones and talk naturally like a phone call, with instant
barge-in. Works with existing `audire` CLI first; no blocking changes to
`audire` required.*

- [ ] Add microphone capture (`cpal`) with Push-to-Talk and local VAD.
- [ ] Wire live turn state machine, shared cancellation tokens, and `< 100 ms`
  barge-in playback stop.
- [ ] Record exact `spoken_prefix` (`[interrupted]`) on barge-in so the brain
  recovers naturally.
- [ ] Add call HUD (`LISTENING` / `THINKING` / `SPEAKING`), inline controls
  (`/mute`, `/ptt`, `/vad`, `/brain`, `/bye`), and per-turn latency reporting
  (`ASR`, `TTFT`, `TTFA`).

## M4 — Soul Pack & Living Memory

*Goal: give the companion persistent identity, expressive multi-mood voice,
and inspectable local memory that survives model changes.*

- [ ] Implement `~/.rusoul/souls/<id>/` loader (`soul.toml`, `persona.md`,
  `voice.toml`).
- [ ] Wire `[mood]` tags to `gpt-sovits-rs` voice profiles and add pre-cached
  `< 150 ms` micro-fillers for slow turns.
- [ ] Add time-of-day and elapsed-gap awareness to session context.
- [ ] Implement local memory layers (`memory/profile.md`,
  `memory/episodes.jsonl`) with `/memory`, `/ephemeral`, edit, and delete
  support.
- [ ] Add async post-call reflection using the configured `reflection` brain.

## M5 — Multi-Brain Collaboration, Senses & Pocket Presence

*Goal: bring the companion beyond the terminal into daily life.*

- [ ] Add multi-brain collaboration: Primary + Specialist delegation ("one
  voice, many minds") and optional local Qwen3 reflex/endpointing.
- [ ] Add opt-in on-demand screen glance (`/screen` or hotkey -> multimodal
  Gemini vision).
- [ ] Add minimal ambient desktop presence (tray icon, global hotkeys, optional
  tiny voice orb).
- [ ] Add private LAN / Tailscale mobile web call client streaming Opus audio
  to your home GPU daemon.
- [ ] Upgrade `Hearing` to a resident/streaming `audire` adapter when `audire`
  is ready, and explore optional AEC for speakerphone mode.

## M6 — Selective Local Actions & Personal Deployment

*Goal: lightweight personal usefulness and rock-solid packaging.*

- [ ] Introduce a small, permissioned personal tool set (reminders, local
  notes, media control) with explicit consent and audit logs.
- [ ] Package CPU / CUDA / Metal builds, daemon service templates, backup and
  full-wipe tooling, and reproducible latency/quality benchmarks.
