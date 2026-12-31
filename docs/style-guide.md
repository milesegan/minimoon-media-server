# Style guide

For the desktop app's window and menu bar panel. They use Pine, Ollumo's design
system. The values are in [look.rs](../gui/src/ui/look.rs), with the shared
controls. Use those before adding anything new. If something doesn't fit, change
the layout or the shared value instead of adding a one-off number.

## The letters

The letters "oll", from Ollumo's logo, show what the server is doing. The l's hang
from the top edge and never change. The o is the light:

- **Whole and gold** while every chosen folder is shared.
- **Partly filled** while a folder is missing or being read for the first time.
- **Empty** when sharing is paused or stopped, or nothing is shared yet.

They're drawn in [letters.rs](../gui/src/ui/letters.rs) from the width of one stem.
Keep one stem clear beside and below them, and put nothing over them. They're the
one showpiece, so keep everything around them quiet. The words under them always say
the same thing, so nobody has to read the letters to know what's happening.

The menu bar icon is the same letters in one color. The o is faint while nothing is
shared, and has a dot above it while a code is waiting.

A folder or song without a cover gets a piece of the letters instead, chosen by its
name so it stays the same.

## Type

Use the system font (Inter on Linux) in three sizes. Weight and color separate text
of the same size.

| Style | Use it for |
| --- | --- |
| `DISPLAY` | The server's name and the digits of a pairing code |
| `HEADING` | The title of a section or dialog |
| `NAME` | The first line of a row or card |
| `LABEL` | Buttons and the server's status |
| `BODY` | Everything else |

Wrap numbers that change in place in `figures`, so they don't shift.

## Color

Take colors from `Look`, which has a light and a dark value for each role.

| Role | Use it for |
| --- | --- |
| `ink`, `muted` | Text, and quieter text |
| `ground`, `panel`, `input` | Surfaces: behind folders, behind devices and menus, and fields |
| `control` | Buttons, and small shapes on a panel |
| `rule`, `track` | Dividers and borders, and what isn't filled or switched on |
| `hover`, `press` | Laid over what the pointer is on |
| `accent`, `on_accent` | The main action, focus, progress and what's playing, and text on it |
| `warn` | Something needs attention |
| `danger` | Something has failed or can't be undone |

The accent is gold on dark and Fern green on light, where gold can't be read. Use
it for one main action at a time.

Pine is the ground behind the letters, in both appearances, and isn't used without
them. Take the colors of anything on it from `Look::on_pine`. The now-playing card
is dark in both appearances too.

## Spacing, sizes and corners

- Gaps are `XS` 4, `S` 8, `M` 12, `L` 16 or `XL` 20.
- Cards and row highlights sit `INSET` from a section's edge, with `PAD` inside.
  Together they make `EDGE`, so all content lines up whether or not it's in a card.
- Rows of the same kind have the same height, and their controls end at `EDGE`.
- Buttons are `SMALL_CONTROL`, `CONTROL` or `BIG_CONTROL` high. Covers are `THUMB`
  or `COVER`.
- Corners are `ROUND` for buttons, covers and rows, and `CARD_ROUND` for cards and
  the sheet. Switches, dots and progress bars are fully round.
- Only nudge by eye to center an icon on its text or line up its visible edge.

## App icon

[generate.swift](../gui/icons/generate.swift) draws every size and format. Change it
there, then run `swift generate.swift` in `gui/icons` on a Mac with Xcode.
