# Voice Pipeline

RuSoul's voice pipeline is designed to evolve in clear, measurable stages from
a single-turn file test to a sub-second live voice call—without forcing
blocking changes on `audire` before they are needed.

## Stage 0 (Implemented): File-turn smoke path (`voice-turn`)

```text
WAV file
  -> Audire CLI process (--json)
  -> DialogueModel (Candle Qwen3)
  -> visible response text
  -> gpt-sovits-rs CLI process
  -> WAV response
```

### Contracts

- `Hearing::transcribe_file` returns recognized text, language, source-audio
  duration, and processing time. [`AudireProcess`](../src/hearing.rs) invokes
  `audire` directly (no shell) and parses typed JSON.
- `Voice::synthesize_to_file` accepts visible spoken text and an output path.
  [`GptSovitsProcess`](../src/voice.rs) invokes `gpt-sovits` with an explicit
  voice profile and validates the output WAV.
- Hidden thinking blocks are stripped before history and synthesis.

### Verified development baseline

Measured on one RTX 4060 Ti (16 GB VRAM) with Audire Whisper (`7.56 s`
Mandarin WAV), Qwen3-0.6B Q4_K_M in Candle, and a local `gpt-sovits-rs` voice
profile:

- ASR: `0.20 s`
- Local LLM: `~109.8 tok/s`
- Output: valid `2.84 s` 32 kHz mono PCM WAV

(Smoke-test measurement, not yet a controlled benchmark.)

## Stage 1 (Next): Resident TTS + Streaming Speech Director

Eliminating per-turn `gpt-sovits-rs` cold starts and pipelining streamed brain
output gives the biggest immediate jump in conversational feel:

```text
User text or audio
  -> Streaming DialogueModel (Gemini / OpenAI-compat / Candle Qwen3)
  -> Speech Director:
       1. Strip <think> blocks and non-spoken Markdown
       2. Parse [mood] tags -> resolve voice profile via voice.toml
       3. Chunk into natural speakable clauses (protect numbers & 字[pinyin+tone])
  -> Pipelined Sentence Queue -> Resident gpt-sovits-rs HTTP (POST /tts)
  -> Interruptible Audio Playback (play sentence N while synthesizing N+1)
```

### Why `POST /tts` sentence pipelining?

Per `gpt-sovits-rs`'s own streaming contract:

- `POST /tts` returns a complete 32 kHz mono PCM16 WAV for each short sentence
  (~88 ms CUDA Graph median on RTX 4060 Ti for short utterances) and cleanly
  overlaps synthesizing sentence `N+1` while playing sentence `N`.
- Every sentence can carry a different `voice` profile name, enabling
  **mid-turn mood switching** (`[playful]` → `[gentle]`) with zero extra TTS
  API changes.
- `POST /v1/audio/speech` with `response_format: "opus"` is available for
  future Stage 3 mobile web calls over LAN/Tailscale.
- Atomic tokens (numbers, decimals, versions, and `字[pinyin+tone]` polyphone
  tags) are never split across chunks, and 1–2 character fragments are avoided.

## Stage 2: Live Call Loop (`rusoul call`)

```text
Microphone (cpal, 16 kHz mono)
  -> Local VAD + endpointing
  -> Utterance buffer -> Audire (current CLI first; resident/streaming later)
  -> Brain Router (Primary + optional Reflex / Vision / Specialist)
  -> Speech Director + Micro-fillers (< 150 ms pre-cached WAVs if slow)
  -> Resident gpt-sovits-rs HTTP queue -> cpal playback
  ^                                           |
  +------ Barge-in detector (< 100 ms stop) --+
```

### Target latency budget (Headphone Call, GPU host)

| Segment | Target (median) | Notes |
| --- | --- | --- |
| Endpointing / VAD tail | `250–450 ms` | Shorter in PTT (`0 ms`); semantic endpointing can tighten VAD later |
| Hearing (`audire`) | `150–300 ms` | Works with existing `audire` CLI first; drops further once `audire` runs resident/streaming |
| Brain TTFT + first clause | `250–500 ms` | Streaming Gemini Flash / local fast brain; micro-filler covers rare spikes |
| TTS first sentence (`gpt-sovits-rs`) | `100–250 ms` | Resident HTTP server with CUDA Graph warm |
| **Total Time-to-First-Audio (TTFA)** | **`~0.8–1.4 s`** | Feels responsive and phone-call natural |
| **Barge-in stop** | **`< 100 ms`** | Instant fade-out + turn cancel + spoken-prefix commit |

## Stage 3: Streaming Audire & Pocket Audio (Deferred / Non-blocking)

`audire` does **not** need to be modified to build Stages 1 and 2. Once the
live call loop, multi-brain router, and Soul Pack are feeling great:

1. Add a resident `audire` adapter (HTTP or stdio worker) to remove process
   spawn overhead and enable partial transcripts during speech.
2. Add optional acoustic echo cancellation (AEC) for speakerphone use without
   headphones.
3. Add WebSocket / WebRTC Opus bridging for mobile pocket calls over LAN or
   Tailscale.
