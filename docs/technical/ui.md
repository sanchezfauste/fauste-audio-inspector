# User interface (`fi-app`)

![The window](../images/main-screen.png)

## Structure

| Module | Role |
|---|---|
| `main.rs` | Wiring: folders, log, settings, the window's size and icon, files given as arguments |
| `paths.rs`, `logging.rs` | Where the application keeps its files, and the log of each day |
| `session.rs` | The tracks and their analysis. It knows nothing of egui |
| `filter.rs` | Which tracks are on show |
| `settings.rs`, `library.rs`, `cache.rs`, `store.rs` | What is kept between sessions: see [Persistence](persistence.md) |
| `export.rs` | Reports and pictures as files |
| `ui/app.rs` | The window as a whole: the top bar, the settings and what is being saved |
| `ui/list.rs` | The tracks by folder, the box and the choice above them, and the keys |
| `ui/result.rs` | The result of one track, explained |
| `ui/spectrogram.rs`, `ui/view.rs` | The spectrogram, and which part of it is on show |
| `ui/graphs.rs` | The loudness along a track, and its average spectrum |
| `ui/listen.rs` | Comparing by ear |
| `ui/dialogs.rs` | The settings and About |
| `ui/look.rs`, `ui/theme.rs` | How each result looks (an icon and words, never colour alone), the fonts and the colours |

## The frame

- **`session`** hands the tracks to the job pool. A thread walks the folders;
  results come back through a channel that `update` empties once a frame and
  never waits for.
- **`ui`** only shows what the session holds. Whatever may wait (dialogs,
  spectrograms, saving, opening a link) runs in a thread of its own.
- **`filter`** picks the tracks again only when the filter or
  `Session::revision` changes.

## Texts

No text is written in the window: all come from `fi-text`
(`crates/fi-text/locales/<tag>/main.ftl`), which also makes the sentences of a
result. So the window, the command and the reports say the same. A test fails
when a language lacks a message, or when a text does not fit the smallest
window.

## The spectrogram

- It is computed when a track is chosen: at most 1024 columns for the whole
  track, and again for the part on show once a zoom has been still for 150 ms. A
  newer request cancels the older. They are not kept.
- Where several columns or rows share a point of the screen, the highest is
  shown, so that a thin line or a click is not lost.
- The lightness of its 256 colours grows evenly: equal steps in level look
  equal.

## Saved files

`export` writes reports (`fi_text::report`, the sections of the command) and
pictures of 1600 × 900, drawn without egui: `Layout` places the texts and `paint`
makes the points. `export::place` always gives the ending `.txt` or `.png`, so
that no choice is a file of audio. This saves one without a window:

```sh
cargo run --release -p fi-app --example picture
```

![A saved picture](../images/guide/saved-picture.png)

## Accessibility

Every control has a name for screen readers, and the tests of the window
(`egui_kittest`) find things by it. The list, the spectrogram and the blind test
have their own [keys](../user/keyboard.md); the rest is reached with Tab.

## Linux

On a Wayland desktop the window goes through XWayland where there is one,
because winit receives no dropped files on Wayland. Letters that Inter lacks
come from the fonts of the system.
