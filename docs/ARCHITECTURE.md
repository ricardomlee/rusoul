# Architecture

RuSoul owns the live conversation loop, multi-brain orchestration, and the
user's portable Soul. Speech engines, language models, and interaction surfaces
sit behind narrow, replaceable contracts.

```text
  [Desktop Mic / Hotkey]   [Ambient Tray / Orb]   [Mobile Web Call (LAN/Tailscale)]
              \                     |                      /
               +--------------------+---------------------+
                                    v
  +-------------------------------------------------------------------------+
  |                         RuSoul Session Runtime                          |
  |                                                                         |
  |  Audio In + VAD/Endpointing -> Hearing (Audire)                         |
  |                                    |                                    |
  |                                    v                                    |
  |  Soul & Memory <---------> Brain Router <-------> Optional Senses/Tools |
  |   - persona & style         - Primary (e.g. Gemini) - Screen glance     |
  |   - working / episodic      - Local Reflex (Qwen3)  - Reminders / notes |
  |   - async reflection        - Specialist (optional)                     |
  |                                    |                                    |
  |                                    v                                    |
  |  Speech Director (spoken sanitizer + sentence chunker + [mood] router)  |
  |                                    |                                    |
  |                                    v                                    |
  |  Voice Queue (gpt-sovits-rs) -> Interruptible Audio Out + Fillers       |
  +-------------------------------------------------------------------------+
```

## Components

| Component | Responsibility |
| --- | --- |
| Session | Call lifecycle, turn state machine, cancellation tokens, barge-in, and interruption tracking |
| Hearing | Audio capture, VAD, endpointing, and `Audire` transcription adapters |
| Brain Router | Model-independent `DialogueModel` contract, provider adapters, and multi-brain collaboration |
| Soul & Memory | Local Soul Packs (`persona`, voice mood map, working/episodic memory, time awareness, post-call reflection) |
| Speech Director | Cleans streamed LLM text for the ear, splits into speakable clauses, routes `[mood]` tags, and triggers pre-cached fillers |
| Voice | Resident `gpt-sovits-rs` sentence-queue synthesis and interruptible playback |
| Surfaces | CLI `call`, minimal desktop presence, and optional LAN/Tailscale mobile web call transport |
| Senses & Tools | Opt-in contextual capabilities (on-demand screen glance, lightweight personal reminders/notes) with explicit consent |

## Event flow and interruption semantics

A live voice turn flows as owned, ordered events tied to a `TurnId` and a
shared cancellation token:

```text
user.speech_started
  -> audio.utterance_ready (or transcript.partial*)
  -> transcript.final
  -> brain.thinking (optional filler trigger if slow)
  -> response.delta* (raw text + optional [mood] directives)
  -> speech.segment_queued* (sanitized spoken text + mood/voice key)
  -> speech.segment_playing*
  -> turn.completed | turn.interrupted { spoken_prefix }
```

### Barge-in contract

When the user begins speaking while RuSoul is thinking or speaking:

1. Playback fades/stops immediately (target `< 100 ms`).
2. The active turn's cancellation token aborts brain streaming and drops all
   queued TTS segments not yet played.
3. The session records **only the text that was actually spoken** (e.g.,
   `assistant: "<spoken_prefix>... [interrupted]"`), so the companion naturally
   knows what the user heard and what got cut off.
4. Note for resident `gpt-sovits-rs`: an already-executing synthesis job on the
   TTS server finishes its current sentence even after the client cancels, so
   RuSoul keeps sentence chunks short and drops any late audio belonging to an
   obsolete `TurnId`.

## Integration strategy

### Voice (`gpt-sovits-rs`)

- **Current baseline:** [`GptSovitsProcess`](../src/voice.rs) invokes the
  `gpt-sovits` CLI per turn (`voice-turn` smoke path).
- **Live call target:** `GptSovitsHttp` connects to a resident `gpt-sovits-rs`
  HTTP server (`POST /tts` for pipelined sentence-by-sentence WAV generation,
  and `POST /v1/audio/speech` with `opus` when streaming to a mobile client).
  Keeping `gpt-sovits-rs` resident eliminates model cold-start latency and lets
  each mood tag map cleanly to a server-side `voices/<name>/voice.json` profile.

### Hearing (`audire`)

- **Current baseline:** [`AudireProcess`](../src/hearing.rs) invokes `audire`
  with `--json` per utterance.
- **Evolution without blocking:** RuSoul does **not** require immediate changes
  to `audire`. The `Hearing` trait supports batch utterance transcription today
  (already fast enough for push-to-talk and VAD-segmented calls) and is
  designed to adopt a resident `audire` HTTP/stdio service or streaming partial
  transcripts whenever `audire` is ready.

### Brains (`DialogueModel` & Collaboration)

- `DialogueModel` is the stable streaming interface for text (and optionally
  multimodal inputs such as an on-demand screenshot).
- Providers include explicit cloud adapters (starting with **Gemini** and
  **OpenAI-compatible** endpoints, plus **Anthropic**) alongside the built-in
  local **Candle Qwen3** backend.
- Multi-brain collaboration lives above `DialogueModel` in the **Brain Router**,
  so any provider can take the role of Primary Companion, Local Reflex,
  Specialist, or Background Reflection model. See [Models & Brains](MODELS.md).

### Process boundaries vs. single binary

Keeping `audire` and `gpt-sovits-rs` behind stable local IPC/HTTP contracts
avoids coupling Candle/CUDA crate versions across three repositories and lets
each service run on its own schedule or even on a dedicated home GPU host.
In-process Rust adapters remain a future optimization once Candle versions
align.

## Trust and privacy boundaries

- **Explicit data egress:** No prompt, memory, or screenshot is ever sent to a
  cloud provider unless that provider is explicitly configured for that role.
  There is no silent cloud fallback.
- **Local-first storage:** Raw microphone audio, Soul Packs, voice profiles,
  and memory files stay on the user's machine by default.
- **Scoped senses:** Screen capture or tools are strictly opt-in per trigger
  (hotkey or explicit verbal request), never silent background surveillance.
- **Auditable memory & logs:** Memories record source and timestamp; logs
  redact private transcript content by default while clearly showing which
  brain backend handled each call.
