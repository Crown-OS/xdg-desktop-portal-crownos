# crownos-portal-dialog

The alert that xdg-desktop-portal-crownos, crownpositor and crown-contextd ask the user with.
It draws an overlay layer in the namespace `crownos-portal-dialog`. crownpositor gives no
synthetic input to that layer while root owns the installed executable
(`/usr/lib/crownos-portal-dialog`).

```text
crownos-portal-dialog --icon warning --title T --message M --cancel Deny \
    --choice grant=Allow --choice always="Always Allow" \
    --checkbox "Remember this choice" --initial true \
    --list "Show" --item "Window list" --item "Titles" --initial 0
```

## The style

The dialog follows the "Popup" page of the CrownOS design file. `dialog/src/view/palette.rs` holds
its colors: the light theme uses the design's "Light" mode and the dark theme its "Black" mode. The
button that says yes follows the accent of the user. The design has no icon, so the dialog accepts
`--icon` but does not draw one.

The design uses tighter letter spacing than the dialog shows: Impeller does not support letter
spacing.

## The answer

The dialog prints nothing. The answer is the exit status, as `crownos_config::consent_dialog`
encodes it; the dialog and the portal depend on crownos-config for it. That module is the one table that the dialog and every caller use.

| Status | Meaning |
|---|---|
| 1 | Declined: Escape, or the dialog closed, without the extra questions' values |
| 2 | Misused: bad arguments, or a question with too many answers |
| 16–255 | Answered: `16 + choice × states + state` |
| any other, or a signal | Nobody was asked |

- `choice` is the index of the chosen `--choice` button, counted over all sections. The cancel
  button counts as one more button after them, so a deny keeps the extra questions' values.
- `state` holds the value of each extra question, the first one lowest: a checkbox has 2 values
  (0 off, 1 on), a list has one value per `--item` (its index). `states` is the product of
  those counts.
- A question must fit: `choices × states ≤ 240`. A question that does not fit exits 2.

## Who it is

The compositor identifies the dialog when it connects, from its executable. Two frames after
start, when its surface shows, the dialog turns `PR_SET_DUMPABLE` off, so no other process of
the user can attach to it and answer.

This depends on `kernel.yama.ptrace_scope=1`, which the CrownOS image sets. With 0, a process of
the user could attach to the dialog in the frames before it turns dumpable off.

The workspace builds with `panic = "abort"`, so a panic ends the dialog by a signal, which
callers read as "nobody was asked". An unwinding panic would exit 101, which is in the answer
range of the table.
