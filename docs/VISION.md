# Vision

## Mission

Build a personal AI voice companion—inspired by the lived-in, conversational
presence of *Her*, speaking in the voice and style chosen by its user—through a
transparent, user-owned Rust runtime.

> Hear locally. Speak in the voice you love. Own the soul forever.

## What makes it feel alive

Most voice assistants feel like a walkie-talkie reading an essay. RuSoul focuses
on the five qualities that turn software into a genuine daily voice companion:

1. **Call-like live rhythm.** Short spoken turns, fast time-to-first-audio,
   natural pauses, and immediate barge-in that remembers what was cut off.
2. **Expressive, user-owned voice.** Powered locally by `gpt-sovits-rs`, a
   companion's voice is not locked to a generic cloud preset—it can shift
   between gentle, playful, sleepy, or serious tones using the user's local
   reference clips.
3. **Replaceable, collaborative brains.** Language models improve every few
   months and excel at different things. RuSoul lets users pair or switch
   between frontier cloud models (such as Gemini for high-EQ dialogue and
   vision), specialist models, and local Candle models—explicitly, with no
   hidden fallback.
4. **A living, portable Soul.** Identity, speech habits, shared memories,
   inside jokes, time awareness, and post-call reflections live in local,
   inspectable files on the user's machine. Swapping the brain never erases the
   companion.
5. **Ambient and pocket presence.** Starts as a frictionless desktop headphone
   call, and grows toward an unobtrusive desktop presence, opt-in screen
   context, and a private phone-to-home voice call backed by your own hardware.

## Honest companionship

RuSoul should feel warm, familiar, and emotionally attentive without becoming
deceptive or manipulative:

- RuSoul is software owned by the user, not a claim of machine consciousness.
- The user can always inspect, edit, export, pause, or delete every memory,
  prompt, voice profile, and routing rule.
- Warmth and personality must not hide uncertainty, errors, or capability
  limits.
- Engagement, dependency, guilt, and emotional pressure are explicit
  anti-goals.

## Open-source engine vs. personal Soul Packs

RuSoul cleanly separates the public runtime from personal character data:

- **The open-source repository** provides the voice companion engine, protocols,
  Soul Pack specification, and clean, permissively licensed demo templates. It
  never ships copyrighted characters or unauthorized voice samples.
- **The user's local Soul directory** (`~/.rusoul/souls/<name>/`) is private
  user data where each owner configures their chosen voice profiles, persona,
  and memory store.

## Non-goals

- Bundling copyrighted characters (such as Samantha from *Her*) or unauthorized
  voice clones in the repository.
- Requiring a hosted RuSoul account or locking memory and identity in a vendor
  cloud.
- Hiding which model received a prompt, screenshot, or audio clip.
- Becoming a heavy general-purpose coding agent before the core voice-call and
  Soul experience feels natural.
- Becoming a training framework for ASR, TTS, or foundation models.
- Replacing medical, legal, mental-health, or emergency professionals.

## Definition of "pure Rust"

Normal RuSoul operation must not require Python, PyTorch, or a Python sidecar.
The runtime, audio loop, session orchestration, Soul and memory engine, API
clients, and local inference paths (`audire`, `gpt-sovits-rs`, and local Candle
models) are written in Rust.

Platform and vendor libraries needed for hardware access—audio devices, CUDA,
Metal, BLAS—remain valid optional backends. Cloud model APIs are explicit,
user-configured network adapters, never silent requirements.
