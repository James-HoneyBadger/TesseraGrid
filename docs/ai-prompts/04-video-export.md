# Phase 04 — 6.7 optional video export (separate approval)

After 6.6 approval, investigate MP4/WebM using optional locally available FFmpeg.
Design a bounded frame-streaming interface shared by native GUI and CLI.
No shell interpolation; explicit argument vector, safe paths, bounded dimensions,
frame count and frame rate, atomic output, cancellation and useful errors.
Do not overwrite existing files without confirmation. No mandatory downloads
or opaque bundled binary. Test frame metadata, deterministic source frames,
encoder absence/failure, cleanup, portability and licensing. Keep GIF unchanged.
Document dependency and supported codecs. Candidate only, no publication.
