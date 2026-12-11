# RuSoul

**A local-first personal AI voice companion built in Rust.**

> Hear locally. Speak in the voice you love. Own the soul forever.

RuSoul is an open-source voice companion runtime inspired by the natural,
phone-call presence of *Her*—speaking in the authorized voice and style chosen
by its user. Its audio pipeline, session orchestration, Soul and memory engine,
and local inference stack are written in Rust with no Python runtime required.

Models change every few months. RuSoul keeps the companion's **ears**
([Audire](https://github.com/ricardomlee/audire)), **voice**
([gpt-sovits-rs](https://github.com/ricardomlee/gpt-sovits-rs)), and **Soul**
(persona, expressive voice palette, and inspectable memory) under your local
control, while letting you plug in—or combine—whichever language models fit
each role best (such as Gemini for high-EQ dialogue and vision, specialist
models for deep tasks, or local Candle Qwen3 for offline privacy and fast
reflex).

## 中文简介

RuSoul 的目标是打造一个**纯 Rust、本地优先、由用户拥有的实时语音 AI
伙伴**——追求接近电影 *Her* 的自然通话临场感，但声音、性格与记忆完全由你自己选择和掌控。

- **听与说留在本地**：耳朵由 [Audire](https://github.com/ricardomlee/audire)
  驱动，声音由 [gpt-sovits-rs](https://github.com/ricardomlee/gpt-sovits-rs)
  本地低延迟合成，支持多情绪参考音色与随时打断。
- **灵魂独立于模型**：人格设定、声音情绪映射和长期记忆以可读文件保存在本机
  `~/.rusoul/souls/` 目录中；你可以随时查看、编辑、备份或彻底删除，换模型也不会丢失“她”。
- **大脑自由选择与协作**：不同模型各有所长——支持显式配置并组合多个大脑（如主对话与视觉用
  Gemini、复杂任务交给专家模型、离线与快速响应使用内置本地 Candle Qwen3），绝不静默上云。

“伙伴”代表持续、自然且有温度的交互体验，不代表项目宣称 AI 具有意识；开源仓库本身不包含任何受版权保护的角色或未授权音色。

## Goals

- **Pure Rust runtime:** no Python service or Python inference runtime is
  required for normal operation.
- **Call-like voice presence:** low time-to-first-audio, short spoken turns,
  expressive mood-tagged speech, and `< 100 ms` barge-in that remembers where
  it was interrupted.
- **User-owned Soul Packs:** portable local directories holding persona, voice
  emotion mappings, and editable memories—completely separate from the public
  repo.
- **Pluggable & collaborative brains:** choose or combine Gemini,
  OpenAI-compatible APIs, Anthropic, and embedded local Candle Qwen3 by role
  (Primary, Reflex, Vision, Specialist, Reflection).
- **Local first & explicit egress:** audio, voice profiles, and memory live on
  your device by default; cloud brains and senses (like on-demand screen
  glance) are always opt-in and visible.
- **Honest companionship:** warm and consistent without pretending to be human
  or using manipulative engagement patterns.

## The RuSoul loop

```text
Microphone (Desktop Call / Ambient Orb / Pocket LAN Web Call)
    |
    v
Audire                 local speech recognition (ears)
    |
    v
RuSoul Core            session, barge-in, Soul & memory, multi-brain router
    |                  (e.g. Gemini + local Candle Qwen3 + optional specialist)
    v
Speech Director        spoken sanitizer, clause chunker, [mood] tag router
    |
    v
gpt-sovits-rs          resident local voice synthesis (expressive mouth)
    |
    v
Speaker / Earphones    interruptible playback + micro-fillers
```

The boundaries stay intentionally clean so `audire`, `gpt-sovits-rs`, language
models, and interaction surfaces can evolve independently.

## Principles

1. The user is the owner, not the product.
2. The Soul outlives any single model provider.
3. Memory requires visibility, editing, and complete deletion.
4. A voice must be used with the speaker's permission; no copyrighted personas
   ship in the repository.
5. Network egress, vision, and actions require explicit user configuration.
6. Graceful degradation is better than hidden cloud fallback.

## Documentation

| Document | Covers |
| --- | --- |
| [Vision](docs/VISION.md) | Product thesis, *Her*-inspired voice presence, honest boundaries |
| [Architecture](docs/ARCHITECTURE.md) | Session runtime, barge-in contract, service integration, trust boundaries |
| [Brains & Models](docs/MODELS.md) | Multi-brain collaboration (Gemini, OpenAI-compat, Anthropic, local Candle Qwen3) |
| [Soul Pack](docs/SOUL.md) | `~/.rusoul/souls/` format, persona, multi-mood voice palette, living memory |
| [Interaction](docs/INTERACTION.md) | `rusoul call`, ambient desktop presence, LAN/Tailscale pocket call |
| [Voice Pipeline](docs/VOICE_PIPELINE.md) | Staged streaming pipeline, `gpt-sovits-rs` sentence queue, latency budget |
| [Roadmap](docs/ROADMAP.md) | Milestones ordered for fastest path to a live voice call |

## Status

RuSoul is at the foundation stage (**M1 complete, M2 next**). The crate
currently ships:

- an embedded local `DialogueModel` backend running quantized Qwen3 directly in
  Candle (`rusoul chat`);
- a working file-based end-to-end voice turn connecting `audire`, local Candle
  Qwen3, and `gpt-sovits-rs` (`rusoul voice-turn`).

Next up (**M2 → M3**): streaming Gemini and OpenAI-compatible brain adapters,
the Speech Director + resident `gpt-sovits-rs` HTTP sentence queue, and the
live headphone call loop (`rusoul call`).

## Local brain (`chat`)

The first run downloads the selected Q4_K_M GGUF model and tokenizer into the
standard Hugging Face cache. Inference, token sampling, and KV caching run in
Candle; llama.cpp, ONNX Runtime, Python, and PyTorch are not runtime
dependencies.

Run a small CUDA smoke test:

```bash
cargo run --release --features cuda -- chat \
  --model 0.6b \
  --prompt "请用两句话介绍你自己。"
```

Start an interactive session with the recommended local model:

```bash
cargo run --release --features cuda -- chat --model 4b
```

Use `/clear` to remove the current in-memory conversation history and `/quit`
to exit. Thinking mode is disabled by default to reduce voice-response latency;
enable it explicitly with `--thinking`.

## First voice loop (`voice-turn`)

`voice-turn` connects one WAV utterance to Audire, the local Candle brain, and
gpt-sovits-rs. All three executables are Rust programs communicating over
explicit arguments and typed JSON:

```bash
cargo run --release --features cuda -- voice-turn speech.wav \
  --audire-bin ../audire/target/release/audire \
  --tts-bin ../gpt-sovits-rs/target/release/gpt-sovits \
  --voices-dir ../gpt-sovits-rs/voices \
  --models-dir ../gpt-sovits-rs/models \
  --voice diana \
  --device cuda \
  --tts-device cuda
```

The recognized text and generated response are printed to the terminal. The
spoken response is written to `outputs/rusoul-response.wav` by default.

## Development

```bash
cargo run
cargo test
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo build --release --features cuda
```

## License

MIT
