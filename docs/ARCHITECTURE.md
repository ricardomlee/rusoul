# Architecture

RuSoul owns the interaction loop and product policy. Speech engines and models
are replaceable capabilities behind narrow contracts.

## Planned components

| Component | Responsibility |
| --- | --- |
| Session | Turn state, cancellation, barge-in, and event ordering |
| Hearing | Audio capture, VAD, and Audire streaming ASR adapter |
| Dialogue | Model-independent generation and context assembly |
| Local brain | Candle Qwen3 GGUF inference, sampling, and KV cache |
| Soul | Personality, relationship state, and response policy |
| Memory | User-visible working, episodic, and semantic memory |
| Tools | Permission checks, execution, results, and audit trail |
| Voice | Sentence scheduling and gpt-sovits-rs streaming TTS adapter |
| Runtime | Configuration, lifecycle, health, metrics, and local APIs |

## Event flow

```text
audio.started
  -> transcript.partial*
  -> transcript.final
  -> response.delta*
  -> speech.segment*
  -> turn.completed
```

An interruption cancels generation and synthesis through the same session
token, then starts a new turn. Components exchange owned events rather than
sharing model-specific state.

## Integration strategy

The first end-to-end adapter connects to the Audire and gpt-sovits-rs Rust CLIs.
Audire returns its typed transcript as JSON; gpt-sovits-rs receives text and a
voice profile through explicit process arguments. This keeps repositories
independently deployable and avoids linking Candle 0.10 and 0.11 CUDA runtimes
into one binary. Both sides implement stable RuSoul `Hearing` and `Voice`
contracts.

Native Rust adapters can remove serialization and process boundaries after the
three repositories share one Candle version. Local HTTP remains an optional
long-running-service deployment, not a requirement for the personal desktop
runtime.

Language-model access follows the same rule. `DialogueModel` is the stable
RuSoul contract; `CandleQwen3` is its first implementation. It uses
`candle-transformers`' native quantized Qwen3 model and does not call
llama.cpp. Remote APIs may be added as explicit adapters, but there is no
silent fallback.

The initial implementation clears the model KV cache and rebuilds the complete
ChatML prompt for every turn. This keeps history semantics simple and correct.
Prefix-cache reuse can be added later after cancellation, history truncation,
and memory insertion rules are stable.

## Trust boundaries

- Raw microphone audio is local unless the user selects a remote backend.
- Stored memory records include source, time, retention, and sensitivity.
- Tool permissions are scoped by capability and can require confirmation.
- Synthesized voices must have documented permission for their intended use.
- Logs redact private content by default and expose network destinations.
