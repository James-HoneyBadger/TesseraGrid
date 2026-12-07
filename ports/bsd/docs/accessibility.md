# Accessibility

Tessera Grid is designed for comfortable, prolonged use.

- **Interface scaling** — the View card scales the whole interface from 75% to
  200%; the choice persists across restarts.
- **Themes** — nine themes including Contemporary Classic (warm ivory surfaces,
  charcoal text, honey accents) and High Contrast. Every theme's foreground and
  cell palette is tested for contrast.
- **Colorblind-friendly states** — the Contemporary Classic cell palette varies
  hue and lightness together so no distinction rests on red/green alone.
- **Keyboard navigation** — every action has a shortcut (press `H` or `F1` for
  the reference); egui's native Tab focus moves between widgets, and focused
  widgets show a visible accent ring.
- **Control sizes** — buttons and rows are sized generously; a Compact spacing
  option is available for users who prefer density.
- **Selected and disabled states** — menu and theme selections are marked, and
  unavailable actions (undo with no history, GIF export with no frames) are
  disabled and explained.
- **Simplified workspace** — hide the Statistics and Export cards with one
  toggle for a focused Configure/Simulate view.

Tooltips appear on hover for the workspace controls and remain available
through egui's native tooltip support.
