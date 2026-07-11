# Local language models

RuSoul's local brain is a replaceable `DialogueModel`. The first backend uses
the quantized Qwen3 implementation shipped by `candle-transformers` 0.11.

## Initial model matrix

| RuSoul name | Model | Quantization | Intended use |
| --- | --- | --- | --- |
| `0.6b` | Qwen3-0.6B | Q4_K_M | Build and inference smoke tests |
| `1.7b` | Qwen3-1.7B | Q4_K_M | Low-latency, always-resident mode |
| `4b` | Qwen3-4B | Q4_K_M | Default personal conversation |
| `8b` | Qwen3-8B | Q4_K_M | Optional higher-quality mode |

The 16 GB RTX 4060 Ti development machine should use 4B as the normal target.
The 0.6B model remains the default CLI download during early development so a
new checkout can validate its toolchain quickly. Model defaults will change
only after measuring Chinese dialogue quality, time to first token, generation
rate, and concurrent ASR/TTS memory use.

## Runtime purity

GGUF is treated as a model container. Candle reads its tensors and performs the
forward pass, KV caching, repeat penalty, and sampling in Rust. The fact that a
GGUF file may have been converted or quantized by another offline tool does not
introduce that tool into the deployed runtime.

Normal operation requires:

- `candle-core` and `candle-transformers`;
- the Hugging Face tokenizer Rust crate;
- Qwen3 tokenizer data and GGUF weights;
- an optional CUDA runtime when the `cuda` feature is enabled.

It does not require Python, PyTorch, Transformers, llama.cpp, or an external
model server.

## Prompt policy

Qwen3 thinking is disabled by default with `/no_think`. A personal voice
companion benefits more from low first-audio latency and concise answers than
from visible reasoning traces on every turn. Explicit `--thinking` mode remains
available for tasks that need deeper reasoning.

The initial system prompt requires RuSoul to be warm, concise, honest about its
nature, and to answer in the user's language. Personality will move into the
versioned Soul configuration once that component exists.

## Model provenance

Tokenizer files come from the official Qwen model repositories. The initial
Q4_K_M files match the repositories and filenames used by Candle's official
`quantized-qwen3` example. Users can override both paths with `--model-file`
and `--tokenizer-file` for offline or independently verified deployments.
