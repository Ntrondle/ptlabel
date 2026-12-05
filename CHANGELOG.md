# Changelog

All notable changes to PTLabel are documented in this file.

## [2.5.4] - 2026-12-05

### Fixes
- **Crash with long text in a fixed-length label:** A long line of auto-sized text in a short fixed-length label could close the app while it shrank the text to fit. It now shrinks down to the smallest size and, if it still doesn't fit, shows the usual "content is longer than the fixed length" warning.
- **Unsaved-changes prompt:** New, Open, Open Recent and dropping a `.ptlabel` file onto the window now ask to save without blocking the window, which could crash on macOS.
- **Edited images are picked up:** Changing an image file on disk now updates the preview and the next print; before, the old picture stayed until the app was restarted.
- **New / Open start clean:** The spreadsheet filter, picked columns and spell-check target of the previous label no longer carry over.
- **Auto-connect setting stays as you set it:** Choosing **No printer (design only)** keeps the app offline for the session without unticking **Auto-connect to discovered printer on launch**.
- **CLI:** Piping output into a command that exits early (`ptlabel list | head -1`) no longer aborts.

### Performance
- **Faster spreadsheet table:** Column widths and filtered rows are computed once per table instead of on every frame, which keeps large sheets smooth while scrolling, selecting and filtering.
- **Less work per frame** for the live preview and the block editors.

## [2.5.3] - 2026-12-01

### Rich Text Formatting
- **Inline italic & underline inside Text blocks:** Highlight any part of a Text block (including `{Column}` spreadsheet placeholders) and click **I** or **U** — or press `⌘I` / `⌘U` (`Ctrl+I` / `Ctrl+U` on Windows) — to mix bold, italic, and underline independently within the same text block. Styled spans preview live in the text area, stay synced while editing or spellchecking, work with automatic wrapping and rotation, and save cleanly in `.ptlabel` files.

## [2.5.2] - 2026-12-01

### Rich Text Formatting
- **Inline bold inside Text blocks:** Highlight any part of a Text block (including `{Column}` spreadsheet placeholders) and click **B** or press `⌘B` / `Ctrl+B` to toggle bold on just that selection while keeping the rest regular. Bold ranges display live in the text area, stay synced while editing or spellchecking, work with automatic wrapping and rotation, and save cleanly in `.ptlabel` files. Clicking **B** with nothing selected continues to toggle whole-block bold.

## [2.5.1] - 2026-12-01

### Text & Spreadsheet Layout
- **Automatic text wrapping (`Wrap`):** Added a **Wrap** control to the Text block toolbar (`Off`, **Balanced lines** for `2–12` roughly equal lines, or **Max width (mm)** for `5–300 mm`) so long text or spreadsheet row names split cleanly across lines instead of stretching labels out. Breaks preferentially on spaces, then delimiters (`_`, `-`, `/`, `,`, `:`, etc.), and falls back to character boundaries only for very long indivisible identifiers.

## [2.5.0] - 2026-12-01

### Interactive Preview
- **Click-to-select & drag-to-reorder blocks:** Click any block directly in the live label preview to select and scroll to its editor card, or drag blocks horizontally in the preview to reorder them with a live drop-slot indicator.

### Settings & Updates
- **Settings dialog (`⌘,` / `Ctrl+,`):** Centralised preferences for appearance theme, auto-connect on launch, default offline tape, saved Wi-Fi hosts, automatic/manual update checks, and clearing recent files.
- **macOS application menu items:** Added **Check for Updates…** and **Settings… (`⌘,`)** to the native **PTLabel** menu bar (with matching menu entries on Windows).

### Fixes & Polish
- **Steadier Excel table trackpad scroll:** Raised the nested table edge scroll threshold to `60 px`.
- **Blank-block bounds fix:** Fixed a debug-mode integer underflow in `Canvas::ink_bounds()` when measuring blank/spacer blocks.

## [2.4.3] - 2026-11-25

### Layout & UI Polish
- **Left-aligned Print panel shortcuts:** Aligned the `⌘P print  ⌘S save  ⌘O open  ⌘N new` shortcut hints (and update indicator) to the left under the footer divider to match the placeholder reminder above it.

## [2.4.2] - 2026-11-25

### Layout & UI Polish
- **Unified `Auto` / `Fixed` length toggles:** Replaced the outlined frame box with standard `32 px` borderless toggle pills matching the adjacent length dropdown, alignment buttons, and `ADD` toolbar.
- **Smooth trackpad scroll past Excel table:** Disabled rubber-band overscroll trap on the nested spreadsheet table and added a small (`24 px`) edge threshold so continuous trackpad swipes and momentum flow smoothly into the label blocks below without getting stuck.
- **Cleaner Excel toolbar & Print panel footer:** Removed the unused **Invert** selection button from the Excel row bar (`All` / `None`), and added a matching horizontal divider between the placeholder reminder and keyboard shortcuts in the Print panel footer.

### Docs, Licensing & CI
- **MIT License & credits:** Added `LICENSE` (MIT), `THIRD_PARTY_LICENSES.txt` for all dependencies, README credits & tested-printer notice, and removed the redistributed Brother PDF.
- **README screenshot workflow fix:** Fixed PEP 668 `pip install` in `.github/workflows/screenshot.yml` using an isolated virtualenv.

## [2.4.1] - 2026-11-25

### Spreadsheet & Selection
- **Auto-select non-empty rows on column pick:** Clicking a spreadsheet column header now selects all non-empty rows for the picked column(s) by default (skipping blank rows while respecting any active filter). Manually checking empty rows or adjusting rows afterwards is preserved on subsequent column picks.

### Layout & UI Polish
- **Preview stepper in preview header:** Moved `Preview ‹ Row N ›` to the right side of the top preview header bar (right next to the live label preview, preventing overlap on narrow windows).
- **2-column `LENGTH` & `ADD` toolbars:** Wrapped controls now stay strictly to the right of the full-height vertical divider and never spill under the `LENGTH` or `ADD` section labels on narrow windows.
- **Segmented `Auto | Fixed` box & naming:** Matched `Auto | Fixed` container height (`32 px`) and corner curvature to the adjacent controls, renamed **Invert** to **Invert color**, and trimmed redundant wording from the update prompt.
- **Automated README screenshot workflow:** Added built-in framebuffer capture (`PTLABEL_SCREENSHOT` + `scripts/screenshot.py`) and a tag-triggered GitHub Action (`.github/workflows/screenshot.yml`) to keep `assets/screenshot.png` in sync automatically.

## [2.4.0] - 2026-11-25

### Chain Printing & Cutting
- **Feed & Cut button for Chain printing:** When **Chain printing** is enabled and a finished label is sitting inside the printer waiting for the next job, a square scissors **Cut** button appears directly beside **Print**. Clicking it feeds out and cuts the waiting label cleanly without ejecting an extra white blank label, then hides automatically until the next chained print.

### Workspace & UI
- **Resizable live preview:** Drag the grip handle below the preview box to resize it (persisted across sessions), or double-click to toggle compact mode. Shrinking the preview dynamically expands the Excel table so large spreadsheets show more rows at once.
- **Dedicated scroll pill rail:** Switched scrollbars to a dedicated non-overlapping right-hand track across the editor and Excel table so scroll pills never cover buttons, card borders, or cells.
- **Cleaner toolbar & Print panel footer:** Moved the `Sequence:` / `Time:` / `Columns:` placeholder reminder into the empty space at the bottom of the Print panel (right above the `⌘P / ⌘S / ⌘O / ⌘N` shortcuts) so the editor extends all the way to the bottom edge; centered and balanced the `LENGTH` / `ADD` section labels at matching `32 px` height; flattened `align_buttons` layout and matched button heights across toolbar and text rows.

## [2.3.0] - 2026-11-25

### Spreadsheet & Excel Selection
- **Merged cells support:** Automatically detects and fills Excel merged regions (`Fill merged`) so every replicate row inherits its group values (e.g. cell line, condition) when previewing and printing.
- **Smart header detection:** Auto-detects the real header row below sparse title/note banners, trims leading empty columns, and allows overriding via right-click (`Use Row N as header row`).
- **Multi-column insertion (`{col1} {col2}`):** Click multiple column headers directly in the table (`1 · Col`, `2 · Col`, …) and click **Add to label** right after **All / Invert / None** to insert them together. The block-level **+ Field** menu also stays open while inserting multiple fields.
- **Faster row selection:** Click-and-drag painting across rows (gap-free), `⇧`-click ranges, tri-state header select-all checkbox, **Invert** button, right-click group selection (`Select all / Only select / Deselect` matching cell values), full single-line display of multi-line cells with hover tooltips, and a **Preview** row stepper (`‹ Row N ›`).
- **Drag and drop:** Drop `.xlsx`, `.xls`, `.ods`, `.csv`, `.ptlabel`, or image files directly onto the window.

### Layout, Rendering & UI
- **Fixed-length auto-scaling:** Auto-sized Text and Sequence blocks now scale down proportionally to fit inside fixed-length labels instead of overflowing.
- **Unified Fixed-length & Presets control:** Merged length presets into the Fixed-length typing dropdown (auto-focused custom mm input on top, container presets below).
- **Update window changelog:** Displays formatted, scrollable **What's new** release notes for every version between the installed build and the latest GitHub release, plus a link to GitHub release notes.
- **Toolbar & status bar polish:** Distinct uppercase `LENGTH` / `ADD` section labels, segmented `Auto | Fixed` toggle, crisp 4-bar text alignment icon buttons, real system bold font for the `123` Sequence icon and changelog bold text, full-height Print panel with bottom shortcuts, and dedicated multi-line `Sequence:` / `Time:` / `Columns:` placeholder reminder in the bottom bar.

### Stability & Windows USB
- **Windows USB (`usbprint.sys`) reliability:** Heap-owned overlapped `Xfer` transfers keep Bulk-IN reads queued instead of cancelling mid-poll (fixing UI stuck at "Connecting…"), keep the USB handle across status timeouts, and add `PTLABEL_USB_TRACE=1` diagnostics.
- **macOS file dialog crash fix:** Dispatched native `rfd` file dialogs off the `App::ui` frame to prevent macOS winit re-entrancy crashes during drag events.
- **Yellow Dev build (`--features dev`):** Separate `PTLabel Dev.app` with yellow icon, isolated profile, `scripts/dev.sh` fast launcher, live-reloaded `dev-ui.json`, and in-app Dev UI Inspector (`⌘⇧D`).

## [2.2.1] - 2026-11-24
- Windows USB printer support via built-in `usbprint.sys` (SetupAPI enumeration, PID table + IEEE 1284 fallback).
- Added `usb` CLI target and PT-P710BT status model code `0x71`.

## [2.2.0] - 2026-11-24
- Native Windows build (`.exe`) with Bluetooth RFCOMM, DirectX 12 renderer, in-window File/Edit menu bar, and self-update.
- Collapsible spreadsheet and block editor boxes with one-line summaries.
- Refreshed UI layout and larger Print button.

## [2.1.2] - 2026-11-23
- Direct macOS IOBluetooth RFCOMM channel for PT-P710BT, fixed-length lab container presets, CLI docs, and `{seq}`/`{seq2}` hiding when referenced in text.
