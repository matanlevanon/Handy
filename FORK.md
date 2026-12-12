# Handy with language routing

A fork of [Handy](https://github.com/cjpais/Handy) that keeps two speech models
loaded and sends each dictation to the right one by the language you speak.

## What it does

1. You hold your normal Handy shortcut and speak.
2. When you release it, Handy's language detector hears the first seconds of
   speech, choosing only between your two routing languages.
3. If the detector is at least 75% sure the clip is in the second language
   (English by default), the clip goes to the fast second model, such as
   Parakeet.
4. Everything else goes to your selected model (for example Whisper Large v3)
   in the main language (Hebrew by default). This model handles both languages,
   so a wrong guess costs some accuracy, never garbled text.
5. Clips with under 0.5 seconds of speech skip detection and go to the
   selected model.

Both models stay loaded, so switching languages costs no reload.

## Settings

Advanced, Language Routing:

- **Route by Language** turns routing on or off.
- **Fast Model** picks the second model from your downloaded models.
  Automatic uses the first downloaded of Parakeet TDT 0.6B v2, Parakeet TDT
  0.6B v3, Parakeet Unified, Parakeet Ultra, Moonshine Base, Cohere
  Transcribe 2 Nano.

The languages and the confidence threshold live in the settings file
(`language_routing_main_language`, `language_routing_second_language`,
`language_routing_min_confidence`). The detector downloads by itself the first
time routing needs it.

Every routing decision is logged, with the detector's scores and timing:
`Language routing: en -> parakeet-tdt-0.6b-v2 (en 94.1%, iw 5.9%; 3.20 s of speech, 41 ms)`.

## Differences from upstream

- `src-tauri/src/managers/transcription/routing.rs` and the routing methods in
  `managers/transcription.rs`: the second engine and the routing decision.
- Settings fields `language_routing_*` and two settings commands.
- Settings UI: `src/components/settings/LanguageRouting.tsx`.
- Updates are off: an upstream update would replace this fork.
- Windows builds are unsigned (no code signing, no updater artifacts). Build
  them with the **Fork Windows Build** workflow in the Actions tab.

## Install

Download the installer from the latest Fork Windows Build run (Artifacts
section) and run the `-setup.exe` file. It installs over upstream Handy and
keeps your models and settings.
Windows SmartScreen warns about the unsigned installer: More info, Run anyway.
