# Build and licensing

First-party standalone application source is MIT under maintainer direction. Earlier GPL grants remain valid. Pico/OS is a separate project and its SDK files retain their applicable licenses; no SDK source is copied into this repository. The application calls firmware services through the ABI table, rather than linking firmware implementations. Build uses the external Pico/OS SDK checkout c68bd956ac5fa0f8dc7b64d50506cb439f3b0da3; the SDK includes material under GPL-3.0-only and previously granted MIT terms. No blanket MIT claim is made for SDK material.

The maintainer previously approved physical operation; the exact firmware, board and artifact checksum from that acceptance have not been established. The older feature/phase-06-release branch is a distinct larger experimental implementation and is not the source of these artifacts.
