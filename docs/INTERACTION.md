# Interaction Design

RuSoul is designed around **voice presence**, not a heavy text-chat interface.
Interaction surfaces evolve in stages so each milestone is immediately usable
in daily life without over-building UI before the voice loop feels right.

## Design principles

1. **Phone-call feel over walkie-talkie feel.** Short turns, low latency,
   seamless interruption, and continuity across pauses.
2. **Zero visual clutter by default.** You should be able to keep coding,
   reading, or walking around while talking—never forced to stare at a wall of
   scrolling chat bubbles.
3. **Explicit control over privacy and senses.** Mic state, active brain,
   memory recording, and screen sharing are always visible and one action away
   from mute or off.
4. **Start where headphones already are.** Real-time voice works best with
   headphones first (eliminating speaker-to-mic feedback loops cleanly), adding
   software acoustic echo cancellation (AEC) later for speakerphone mode.

## Surface roadmap

### Stage 1: `rusoul call` — Desktop Headphone Call (First Target)

A clean, low-friction live voice session launched from the terminal (or a
desktop shortcut), using native Rust audio I/O (`cpal`).

- **Two capture modes:**
  - **Hands-free (VAD + Barge-in):** talk naturally like a phone call;
    speaking while RuSoul talks interrupts playback immediately.
  - **Push-to-Talk (PTT):** hold a key (or toggle hotkey) in noisy rooms or
    when testing without headphones.
- **Minimal live HUD:**
  - Current state (`LISTENING`, `THINKING [gemini]`, `SPEAKING [gentle]`,
    `MUTED`)
  - Rolling transcript (user + companion) with `[interrupted]` markers when
    cut off
  - Per-turn latency line (`ASR`, `TTFT`, `TTFA`, active brain)
- **Inline controls during a call:**
  - `/mute` — toggle microphone
  - `/ptt` / `/vad` — switch between push-to-talk and hands-free
  - `/brain <name>` — switch primary brain mid-call (e.g., `gemini`, `local`)
  - `/screen` — capture current screen/window once and discuss it (opt-in)
  - `/ephemeral` — pause saving memories for this call
  - `/memory` — inspect loaded memories
  - `/bye` — end call gracefully and trigger async post-call reflection

### Stage 2: Ambient Desktop Presence

Once `rusoul call` feels effortless, wrap the same local daemon with an
unobtrusive desktop surface:

- **Menu bar / system tray icon** showing call state, active Soul, and active
  brain.
- **Optional tiny floating voice orb** (subtle breathing waveform for
  listening/thinking/speaking—no giant chat window unless expanded).
- **Global hotkeys:**
  - Toggle call / mute microphone
  - Push-to-talk from any app
  - "Look at this" hotkey (captures active window for multimodal context while
    talking)

### Stage 3: Pocket Call (Mobile Web Client via LAN / Tailscale)

To approach the true *Her* pocket-companion experience while keeping `audire`,
`gpt-sovits-rs`, and your Soul 100% on your home GPU machine:

```text
  [Phone + Earphones (Mobile Browser / PWA)]
        |  WebRTC / WebSocket (Opus audio over LAN or Tailscale)
        v
  [Home PC: rusoul daemon + audire + gpt-sovits-rs (GPU)]
        |  Explicit configured brain (e.g. Gemini / local)
        v
  [Audio response streamed back as Opus -> Earphones]
```

- Zero app-store lock-in: a minimal audio-first mobile web page hosted by
  `rusoul` on your private network (LAN or Tailscale).
- Uses `gpt-sovits-rs`'s native Ogg/Opus (`48 kHz`) encoding or low-latency
  PCM/Opus framing for crisp mobile bandwidth.
- Simple call screen: Soul avatar/orb, mute button, push-to-talk toggle,
  camera/photo snap button (optional "look at this"), and hang-up.

## Conversation craft

Technology alone does not create presence; subtle conversational rules matter
just as much:

- **Spoken length:** favor 1–3 sentences per turn. If a topic genuinely needs a
  longer explanation (e.g., debugging or summarizing a document), ask or break
  it into back-and-forth beats instead of lecturing for 45 seconds.
- **Interruption grace:** if interrupted mid-sentence, do not repeat the entire
  previous answer from the beginning unless asked; respond naturally to what
  the user just interjected.
- **Time-of-day & gap awareness:** inject current local time and elapsed time
  since the previous turn/session into the Soul context so greetings and tone
  match reality (late night vs. morning, back after 5 minutes vs. 4 days).
- **Gentle, opt-in proactivity (later):** if enabled by the user, the companion
  can surface lightweight check-ins (e.g., a requested reminder or a quiet
  check-in after long focus sessions) with strict quiet-hours rules—never
  spammy or guilt-inducing.
