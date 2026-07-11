# Vision

## Mission

Build a personal AI companion that can hear, understand, remember, act, and
speak through a transparent Rust stack controlled by its user.

## What “personal companion” means

RuSoul should become familiar without becoming manipulative. It should maintain
a consistent voice and interaction style, preserve useful context across time,
and help with real tasks. The user must always be able to see what it knows,
correct it, delete it, restrict it, or turn it off.

The relationship is grounded in honest product behavior:

- RuSoul is software, not a human or a claim of machine consciousness.
- Warmth and personality must not conceal uncertainty or capability limits.
- Engagement is not an objective to maximize at the expense of the user.
- Dependency, exclusivity, guilt, and emotional pressure are anti-goals.

## Product promise

RuSoul should eventually provide:

- natural Mandarin, English, and code-switched voice conversation;
- low-latency streaming with barge-in and interruption;
- durable, user-editable memory with provenance and retention controls;
- pluggable local or explicitly configured remote language models;
- a permissioned tool system for files, applications, devices, and services;
- one coherent personality across sessions and devices chosen by the user;
- observable decisions, logs, resource use, and network activity;
- practical CPU, CUDA, and Metal deployment where supported.

## Non-goals

- Reproducing Samantha from *Her* or any other copyrighted character.
- Cloning a person's voice without informed permission.
- Requiring a hosted account or permanent internet connection.
- Hiding cloud fallbacks, telemetry, tool calls, or stored memories.
- Becoming a training framework for ASR, TTS, or foundation models.
- Replacing medical, legal, mental-health, or emergency professionals.

## Definition of “pure Rust”

Normal RuSoul operation must not require Python, PyTorch, or a Python sidecar.
The application, orchestration, protocols, memory engine, audio pipeline, and
supported model inference paths should be written in Rust.

Platform libraries and vendor runtimes required to access hardware—audio APIs,
CUDA, Metal, BLAS, and equivalent acceleration layers—may be used behind clear,
optional interfaces. Model conversion and training may remain separate offline
workflows, but a deployed RuSoul instance should be a Rust process or a set of
Rust services.
