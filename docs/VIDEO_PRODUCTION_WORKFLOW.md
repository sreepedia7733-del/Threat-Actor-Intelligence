# Free Hybrid Video Production Workflow

## Project boundaries

This workflow belongs to **Threat Actor Intelligence**, not Cyber Digest or CTIA.

- Episode target: approximately 50 minutes.
- Language: English.
- Narration: Google Gemini TTS, with one consistent warm, natural presenter voice.
- Visual style: hybrid whiteboard/sketch diagrams plus restrained cinematic cybersecurity visuals.
- Budget: zero-cost software and free-tier/manual services only; never enable billing or silently switch to a paid service.
- Editorial policy: preserve the repository's human-controlled verification. AI may assist research and drafting, but it must not mark stories verified.
- No MITRE ATT&CK mapping.
- No automatic YouTube publishing.
- Target cadence: weekly report consolidation; production remains resumable and manually approved.

## Free toolchain

| Purpose | Tool | Use |
|---|---|---|
| Orchestration and validation | Existing Rust CLI | Run stages, manifests, checks and resume |
| Narration | Gemini TTS in Google AI Studio free tier, where available | Generate chapter-sized WAV/MP3 segments; check current quotas before each run |
| Vector diagrams and whiteboard assets | Inkscape | Create original SVG maps, timelines, actor cards and architecture diagrams |
| Video assembly and editing | FFmpeg | Automated scene rendering, transitions, audio mixing, subtitles and final encoding |
| Human review/editing | Kdenlive | Optional free desktop review and timeline corrections |

**Zero-cost guardrail:** Gemini TTS free access/quotas can change. Use AI Studio's free tier only when available without enabling billing. The production pipeline must stop with a clear TTS quota/access-blocked status rather than enabling billing or switching providers. Keep API keys out of Git and GitHub Actions logs.

## Pipeline stages

Each stage writes to a per-episode workspace and updates an episode manifest. A stage may run only when its prerequisites pass. Completed stages are reused unless their input hashes change.

1. **Collect** — gather RSS/Atom and other configured sources; persist source URL, publisher, publication date, event date (if known), retrieval date and content hash.
2. **Deduplicate and correlate** — merge duplicate reporting while retaining every independent source; do not count syndications as independent corroboration.
3. **Verify** — human review of each material claim, actor attribution, date, victim and impact. Record confirmed, disputed, unverified or unknown; only human-approved verified claims enter factual narration.
4. **Weekly report** — generate the previous-seven-days report and clearly separate new activity from older background intelligence.
5. **Episode selection** — select stories based on evidence quality, relevance and diversity. Exclude unsupported claims; preserve uncertainty and attribution confidence.
6. **Script** — generate a 6,000–6,500-word draft for roughly 45–50 minutes at a measured documentary pace. Attach source IDs to every factual paragraph. Include plain-language explanations, defensive impact and transitions. Do not add MITRE ATT&CK mappings.
7. **Editorial gate** — validate every factual claim against the evidence ledger; ensure event dates and publication dates are not confused; require human approval before TTS.
8. **Scene plan** — create a structured scene manifest. Every scene has a stable ID, chapter, narration segment, duration target, visual type, asset paths, on-screen text, source IDs and transition.
9. **Asset generation** — produce original SVG whiteboard diagrams in Inkscape; use properly licensed/public-domain images or original abstract visuals for cinematic inserts. Record provenance and licence for every external asset. Do not fabricate screenshots, logos, evidence or IOCs.
10. **Gemini TTS** — generate one chapter/short segment at a time using the same voice and style direction. Save each audio file with its script hash and model/voice metadata. Retry only failed segments.
11. **Audio validation** — check file readability, non-zero duration, clipping/silence, sample rate, channel count and expected duration. Reject missing, truncated or mismatched segments.
12. **Subtitles** — create SRT per chapter from the approved narration, then align and validate timestamps against generated audio. Keep technical names and acronyms consistent.
13. **Scene rendering** — convert SVG to video-ready frames and animate with FFmpeg (slow pans, zooms, draw-on/reveal effects, callouts and restrained transitions). Use whiteboard scenes for explanations and cinematic inserts for atmosphere, never as substitutes for evidence.
14. **Chapter assembly** — combine each chapter's scenes, narration, subtitles and licensed background audio. Validate chapter duration and audio/video synchronisation.
15. **Final assembly** — concatenate validated chapters; render 1920x1080, 16:9, H.264 video with AAC audio. Retain a clean master and a subtitle sidecar.
16. **Quality assurance** — inspect opening, every chapter boundary and ending; check black frames, missing assets, text safe areas, spelling, audio peaks, sync, total duration and source credits. Human approval required.
17. **Publishing package** — generate title options, description, chapters, source list, tags and 1280x720 thumbnail. Do not upload or schedule automatically; publishing remains a separate manual action.

## Visual grammar for the hybrid style

- **Whiteboard/sketch (about 60–70%)**: white/light grid background, black/grey hand-drawn outlines, blue defensive actions, red attacker highlights, simple labels and progressive drawing/reveal.
- **Cinematic (about 20–30%)**: dark blue/charcoal abstract server rooms, network maps, cloud infrastructure and non-identifying atmosphere; slow movement and restrained use.
- **Evidence/title cards (about 10%)**: source name, publication date, claim status, timeline, key finding and chapter title.
- Keep text concise and readable; never put long paragraphs on screen.
- Every scene must be traceable to a narration segment and (where factual) one or more source IDs.

## Narration voice direction

Use a single consistent English presenter voice: warm, gentle, friendly, clear and confident; neutral international English with natural pacing; measured delivery for technical terms; serious but not sensational. Keep the voice identity fixed across chapters. Put delivery instructions in TTS style metadata rather than transcript text so instructions are not spoken aloud.

## Episode workspace layout

    output/
      episodes/YYYY-MM-DD/
        episode_manifest.json
        research/
          sources.json
          evidence_ledger.json
          weekly_report.md
        script/
          episode.md
          chapters/
        scenes/
          scene_manifest.json
          assets/
            svg/
            images/
            licenses/
        audio/
          chapters/
          final_narration.wav
        subtitles/
          chapters/
          episode.srt
        renders/
          chapters/
          episode_master.mp4
        publishing/
          thumbnail.png
          metadata.md
        qa/
          validation.json
          review_checklist.md

Generated media should remain outside Git history. Commit source code, configuration, templates and small reusable assets only. Add episode output paths and credentials to .gitignore.

## Manifest and resume rules

The episode manifest should record:
- episode ID and reporting window;
- current stage and stage status;
- source/script/scene input hashes;
- output paths, file sizes and durations;
- Gemini model/voice metadata and quota status;
- validation results and timestamps;
- human approvals and unresolved claims.

Use statuses: pending, running, passed, failed, blocked, needs_review. A failed stage must not invalidate unrelated completed stages. Resume should restart from the earliest failed or input-changed stage. Do not overwrite approved research or scripts without recording a new version.

## Required validation gates

- Research: source URL resolves; publisher and publication date recorded; event date separated.
- Verification: each factual claim has evidence and human decision; attribution uncertainty retained.
- Script: 6,000–6,500 words target; all factual paragraphs have source IDs; no unsupported claims.
- Scenes: every scene has a narration segment and asset; asset licence/provenance recorded.
- TTS: all segments present, playable and generated from the approved script hash.
- Subtitles: valid SRT; timestamps within episode duration; no empty or malformed overlapping cues.
- Render: expected resolution/frame rate/codecs; duration near target; no missing chapters or black-frame gaps.
- QA: human sign-off before publishing package is marked ready.

## Resource and execution policy

- Do not render 50-minute videos in GitHub Actions. Actions should run Rust formatting, compilation, tests and lightweight manifest/schema checks.
- Run media generation and FFmpeg rendering on the user's local computer to avoid hosted-runner limits and large artifact storage.
- Process one chapter at a time; keep intermediate files and resume from the last successful stage.
- Use low-resolution preview renders before final 1080p rendering.
- No paid stock footage, paid animation software, paid TTS, paid APIs or cloud storage.
- Never enable Google Cloud billing as an automatic fallback.
- Keep final YouTube upload and scheduling manual.

## Implementation sequence

1. Confirm the current Rust commands and add structured episode-manifest/status support.
2. Add scene-manifest schema and deterministic asset naming.
3. Implement Gemini TTS chapter adapter with explicit free-tier/manual mode and quota-block handling.
4. Implement SVG-to-scene rendering and FFmpeg chapter assembly.
5. Implement subtitle generation/alignment and media validation.
6. Add final assembly, QA report and publishing metadata generation.
7. Test with a 60–90 second sample, then one 5-minute chapter, before attempting a full episode.

Do not mark the workflow complete until a sample passes every stage and a full episode passes human QA.
