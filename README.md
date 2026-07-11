# RuSoul

**A local-first personal AI companion built in Rust.**

> Hear. Think. Speak. Locally.

RuSoul is an open-source effort to build a personal AI companion whose runtime,
orchestration, speech pipeline, memory, and model inference are implemented in
Rust. It should feel present and conversational while remaining software the
user can inspect, control, and run on their own hardware.

RuSoul is not a recreation of a fictional character. It is an original,
user-owned system for natural voice conversation, durable memory, and useful
local actions.

## 中文简介

RuSoul 的目标是打造一个**纯 Rust、本地优先、由用户拥有的个人 AI
伙伴**。它能够自然地听、思考和说话，记住用户明确允许它记住的内容，并通过
可审计的工具完成实际任务。

“伙伴”代表持续、自然且有个性的交互体验，不代表项目宣称 AI 具有意识。

## Goals

- **Pure Rust runtime:** no Python service or Python inference runtime is
  required for normal operation.
- **Local first:** private conversations and memories stay on the user's device
  by default.
- **Voice first:** low-latency listening and speaking, including streaming and
  natural interruption.
- **User owned:** users choose their models, voice, memory policy, tools, and
  network access.
- **Model independent:** speech and language models are replaceable backends,
  not permanent architectural dependencies.
- **Honest companionship:** a consistent personality without pretending to be
  human, conscious, or a licensed fictional character.
- **Auditable action:** tool calls are permissioned, observable, and reversible
  wherever possible.

Pure Rust describes the application and inference stack. Optional system and
vendor libraries used for audio devices or hardware acceleration, such as CUDA
or Metal, remain valid platform backends.

## The RuSoul loop

```text
Microphone
    |
    v
Audire                 local streaming speech recognition
    |
    v
RuSoul Core            dialogue, personality, memory, policy, tools
    |
    v
gpt-sovits-rs          local streaming speech synthesis
    |
    v
Speaker                interruptible playback
```

- [Audire](https://github.com/ricardomlee/audire) provides the ears.
- RuSoul Core provides identity, reasoning, memory, permissions, and action.
- [gpt-sovits-rs](https://github.com/ricardomlee/gpt-sovits-rs) provides the
  voice.

The boundaries are intentionally stable so each component can evolve or be
replaced independently.

## Principles

1. The user is the owner, not the product.
2. Privacy is a default, not an optional mode.
3. Memory requires visibility, editing, and deletion.
4. A voice must be used with the speaker's permission.
5. Network access and consequential actions require explicit policy.
6. Graceful degradation is better than hidden cloud fallback.

## Status

RuSoul is at the foundation stage. The current crate establishes the project
identity and includes its first local dialogue backend: quantized Qwen3 running
directly in Candle. The next functional milestone is a push-to-talk
conversation loop joining Audire, the local brain, and gpt-sovits-rs.

See [Vision](docs/VISION.md), [Architecture](docs/ARCHITECTURE.md), and
[Roadmap](docs/ROADMAP.md). Local model choices are documented in
[Models](docs/MODELS.md), and the current end-to-end integration is described
in [Voice pipeline](docs/VOICE_PIPELINE.md).

## Local brain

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

Start an interactive session with the recommended development model:

```bash
cargo run --release --features cuda -- chat --model 4b
```

Use `/clear` to remove the current in-memory conversation history and `/quit`
to exit. Thinking mode is disabled by default to reduce voice-response latency;
enable it explicitly with `--thinking`.

## First voice loop

`voice-turn` connects one WAV utterance to Audire, the local Candle brain, and
gpt-sovits-rs. All three executables are Rust programs. Until their Candle
versions are aligned, RuSoul uses explicit process arguments and Audire JSON as
the stable boundary rather than linking two Candle/CUDA versions into one
binary.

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
spoken response is written to `outputs/rusoul-response.wav` by default. This is
currently a file-turn integration test, not yet live microphone streaming.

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
