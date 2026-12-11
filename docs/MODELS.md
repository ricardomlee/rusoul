# Brains & Multi-Model Collaboration

RuSoul treats intelligence as a **replaceable, composable layer**. No single
model is best at everything: one model may feel warmest and sharpest in live
bilingual voice conversation, another may excel at deep coding or reasoning,
and a small local model can run completely offline in milliseconds.

Every provider implements the same streaming `DialogueModel` contract, and the
**Brain Router** lets users choose one brain—or let multiple brains collaborate
by role—with full transparency and zero silent fallback.

## Supported and planned providers

| Provider | Transport | Strengths | Status |
| --- | --- | --- | --- |
| **Candle Qwen3** (local) | Embedded pure Rust (`candle-transformers`) | Zero external deps, offline, private, fast reflex on GPU | Implemented (`0.6b`/`1.7b`/`4b`/`8b`) |
| **Gemini** | Native streaming HTTPS (SSE) | Natural conversational EQ, low TTFT, native vision/screen glance, long-context reflection | Planned (first cloud adapter) |
| **OpenAI-compatible** | Streaming Chat Completions / Responses SSE | Works with OpenAI, DeepSeek, Groq, OpenRouter, Ollama, vLLM, llama-server | Planned |
| **Anthropic** | Native Messages streaming SSE | Nuanced prose, coding, thoughtful long-form reasoning | Planned |

## Brain roles & collaboration

Instead of forcing one model to handle every job, a Soul can assign models to
distinct **roles** (or point all roles to a single model for simplicity):

| Role | What it does | Typical choice |
| --- | --- | --- |
| **Primary (Conversation)** | Owns the companion's voice, persona, emotional tone, `[mood]` tags, and spoken phrasing | Gemini (e.g. Gemini Flash / Pro) or user's preferred high-EQ model |
| **Reflex (Fast / Local)** | Optional ultra-fast local helper: offline fallback, semantic endpointing hints, quick intent routing, privacy gate | Local Candle Qwen3 (`0.6b` / `1.7b` / `4b`) |
| **Vision (Multimodal)** | Optional on-demand visual understanding when the user asks "look at my screen / photo" | Gemini (native multimodal) or any vision-capable configured brain |
| **Specialist (Deep)** | Optional delegated brain for heavy coding, research, or complex multi-step problems | Anthropic / OpenAI / Gemini Pro / reasoning model |
| **Reflection (Background)** | Runs asynchronously after a call ends to distill episodes, facts, and follow-ups into local memory files | Fast low-cost cloud model (e.g. Gemini Flash) or local Qwen3 |

### Collaboration patterns

1. **Single-Brain Mode (simplest)**
   One model handles live conversation (and optionally reflection). Great for
   getting started with Gemini alone or local Qwen3 alone.
2. **Primary + Specialist Delegation ("One Voice, Many Minds")**
   The Primary brain always speaks in the companion's voice and style. When a
   turn needs deep technical analysis or coding help, RuSoul delegates the
   heavy lifting to the Specialist brain (optionally playing a short filler
   like `"嗯，这个我仔细想一下…"` while waiting), then passes the concise
   result back so the Primary brain delivers it naturally in character.
3. **Fast Local Reflex + Cloud Primary**
   Local Qwen3 runs alongside `audire` and `gpt-sovits-rs` for instant
   turn-taking / privacy classification, while the Primary cloud brain drives
   actual conversation—and if the network drops or the user switches to
   `/brain local`, conversation degrades gracefully and visibly to the local
   model.
4. **Explicit Privacy Mode**
   Users can lock a Soul or a single call (`/brain local` or `/ephemeral`) to
   100% local execution. RuSoul never silently reroutes a local-only session
   to a cloud API.

### Example configuration (`brains.toml`)

```toml
[providers.gemini_fast]
kind = "gemini"
model = "gemini-2.5-flash"
api_key_env = "GEMINI_API_KEY"
supports_vision = true

[providers.gemini_pro]
kind = "gemini"
model = "gemini-2.5-pro"
api_key_env = "GEMINI_API_KEY"
supports_vision = true

[providers.openai_compat]
kind = "openai-compatible"
base_url = "http://127.0.0.1:11434/v1"
model = "qwen3:14b"

[providers.local_qwen]
kind = "candle-qwen3"
size = "1.7b"
device = "cuda"

[roles]
primary = "gemini_fast"
vision = "gemini_fast"
specialist = "gemini_pro"
reflection = "gemini_fast"
reflex = "local_qwen"
```

## Embedded local brain (Candle Qwen3)

RuSoul's first implemented backend runs quantized Qwen3 directly in Rust via
`candle-transformers` 0.11—no Python, PyTorch, llama.cpp, or external server
required.

| RuSoul name | Model | Quantization | Intended use |
| --- | --- | --- | --- |
| `0.6b` | Qwen3-0.6B | Q4_K_M | Build/inference smoke tests, ultra-light reflex |
| `1.7b` | Qwen3-1.7B | Q4_K_M | Always-resident local reflex alongside ASR + TTS |
| `4b` | Qwen3-4B | Q4_K_M | Offline personal conversation on 16 GB VRAM |
| `8b` | Qwen3-8B | Q4_K_M | Higher-quality offline mode when VRAM allows |

### Local VRAM budget note (16 GB GPU)

On a 16 GB GPU (such as an RTX 4060 Ti), `gpt-sovits-rs` (F32 inference) and
`audire` share VRAM with any resident local LLM:

- When using a **cloud Primary brain** (e.g., Gemini), nearly all GPU VRAM
  stays free for fast `gpt-sovits-rs` CUDA Graph synthesis and `audire`,
  leaving plenty of headroom for `0.6b`/`1.7b` if local reflex is enabled.
- When running **100% offline**, `1.7b` or `4b` is the practical sweet spot.

### Prompt policy & runtime purity

- Qwen3 thinking is disabled by default (`/no_think`) for low first-audio
  latency; `--thinking` enables explicit reasoning when desired.
- Hidden `<think>...</think>` blocks are always stripped before conversation
  history and speech synthesis.
- GGUF is treated purely as a weight container read by Candle in Rust. Users
  can override paths with `--model-file` and `--tokenizer-file` for offline
  deployments.
