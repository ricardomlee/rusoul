# Voice pipeline

RuSoul's first complete voice turn is deliberately small and measurable:

```text
WAV file
  -> Audire Rust process
  -> typed transcript JSON
  -> Candle Qwen3 in RuSoul
  -> visible response text
  -> gpt-sovits-rs Rust process
  -> WAV response
```

## Contracts

`Hearing::transcribe_file` returns recognized text, language, source-audio
duration, and processing time. The initial `AudireProcess` adapter never invokes
a shell and requests machine-readable JSON.

`Voice::synthesize_to_file` accepts visible assistant text and an explicit
destination. The initial `GptSovitsProcess` adapter selects an authorized voice
profile and verifies that the resulting WAV exists and contains audio data.

The dialogue backend receives only transcript text. Hidden Qwen thinking blocks
are removed before both conversation history and speech synthesis.

## Verified development path

The first CUDA end-to-end run used:

- Audire Whisper with a 7.56-second Mandarin reference WAV;
- Qwen3-0.6B Q4_K_M in Candle;
- the local `diana` gpt-sovits-rs voice profile;
- one RTX 4060 Ti with 16 GB VRAM.

Observed results were 0.20 seconds for ASR, approximately 109.8 generated LLM
tokens per second, and a valid 2.84-second 32 kHz mono PCM response. These are
smoke-test measurements, not yet controlled benchmarks.

## Next steps

1. Add microphone capture and push-to-talk cancellation.
2. Stream partial Audire transcripts instead of waiting for a complete WAV.
3. Segment visible LLM text and start TTS before the full response completes.
4. Unify Candle versions and add native in-process adapters.
5. Measure time to first transcript, first token, and first audio.
