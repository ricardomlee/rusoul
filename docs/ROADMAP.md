# Roadmap

## M0 — Foundation

- Define the mission, principles, and component boundaries.
- Establish a buildable Rust crate and project conventions.
- Decide the event and cancellation contracts.

## M1 — First conversation

- Capture microphone audio with push-to-talk.
- [x] Transcribe one WAV turn through Audire.
- [x] Define a model-independent dialogue backend.
- [x] Generate streamed text through quantized Qwen3 in Candle.
- [x] Speak one generated response through gpt-sovits-rs.
- [x] Provide a text transcript and clear process errors.

## M2 — Natural voice loop

- Stream partial transcripts and response sentences.
- Add voice activity detection and barge-in.
- Measure first-token, first-audio, and end-to-end latency.
- Support Mandarin, English, and code-switching end to end.

## M3 — Memory and identity

- Add short-term session memory.
- Add durable memory with provenance, inspection, editing, and deletion.
- Separate user facts, preferences, episodes, and assistant identity.
- Make personality configurable and versioned.

## M4 — Safe action

- Introduce a typed tool interface and capability permissions.
- Add confirmations, cancellation, timeouts, and an audit log.
- Ship a small set of useful local tools.

## M5 — Personal deployment

- Package CPU and supported GPU builds.
- Add local service and desktop lifecycle integration.
- Document data backup, migration, and complete deletion.
- Benchmark quality, latency, memory, and real-time factor.
