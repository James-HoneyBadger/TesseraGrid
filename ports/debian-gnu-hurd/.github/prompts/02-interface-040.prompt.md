---
description: 0.4.0 desktop interface and editing
---
# 0.4.0 — Interface
Start only after 0.3.1 acceptance. Audit current actions and UI behavior. Design simple File/Edit/Simulation/View/Patterns/Help menus; keyboard shortcuts, status and About; panning and zoom anchored predictably; accessible focus and menu dismissal; selection/copy/paste and bounded undo/redo. Keep X11 and Rust 1.85, no required desktop toolkit. Implement incremental vertical slices, with testable action model and safe file selection (paths, cancellation, unicode where supported, explicit overwrite confirmation or no overwrite). Protect unsaved edits, no silent data loss. Handle tiny/maximized windows, dialog focus and expose. Preserve existing keyboard controls and classic style. Native test both GUI and CLI, package candidate, owner workflow checks. Stop before publication.
