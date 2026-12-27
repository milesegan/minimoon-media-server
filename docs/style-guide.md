# Style guide

For the desktop app's window and menu bar panel. The values are in
[look.rs](../gui/src/ui/look.rs), with the shared controls. Use those before adding
anything new. If something doesn't fit, change the layout or the shared value
instead of adding a one-off number.

## The moon

The moon shows what the server is doing: full while sharing, glowing while
something plays, partly eclipsed when something's missing, a crescent when
paused, new before anything is shared and red when the server isn't running. It's
the one showpiece, so keep everything around it quiet.

## Type

Use the system font (Inter on Linux) in three sizes and whole weights. Weight and
color separate text of the same size.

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
| `ink`, `ink2`, `dim` | Text, from strongest to quietest |
| `main`, `side`, `menu`, `input` | Surfaces |
| `line`, `edge`, `fill` | Dividers, control borders and quiet fills |
| `accent` | Selection, focus, progress and text buttons |
| `live` | What's playing now, and brief confirmations such as "Copied" |
| `warn` | Something needs attention |
| `danger` | Something has failed or can't be undone |

Gold marks the main action, a waiting code and where a dragged folder will land.
The now-playing card, the code card and notices look the same in both themes.

## Spacing and corners

- Gaps are 4, 8, 12, 16 or 20.
- Cards and row highlights sit `INSET` from a section's edge, with `PAD` inside.
  Together they make `EDGE`, so all content lines up whether or not it's in a card.
- Rows of the same kind have the same height, and their controls end at `EDGE`.
- Corners are `ROUND` for buttons, covers and rows, and `CARD_ROUND` for cards and
  the sheet. Switches, dots and progress bars are fully round.
- Only nudge by eye to center an icon on its text or line up its visible edge.
