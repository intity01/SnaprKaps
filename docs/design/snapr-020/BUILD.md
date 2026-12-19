# SNAPR-020: the editor window in glass

Picked by the owner on 2026-12-18: **B, "Draw above, finish below"**. The pictures are in
`index.html` (open it in a browser; the pick is the second one).

| Part | Rule |
| --- | --- |
| Title | A band of its own like Settings: bear left, name in the middle, Windows' buttons right. |
| Top bar | Bear (drag it to move the tools, double-click to put them back), then the ten tools. Icons only; a dark tip names each one with its key. |
| Strip | Beside the tools, or under them in a window too narrow for both. Colours and widths only for tools that use them. Crop shows the size and **Remove crop**. While previewing it shows the result's size and **Back to edit**. |
| Bottom bar | Undo, redo; zoom; preview, frame; copy text, save and the yellow **Copy**. |
| Frame panel | Floating glass at the right. The fitted picture makes room for it. |
| Picture | Fitted, it is never under a bar. Zoomed in, every part can be dragged out from under them. |
| Glass | The real picture behind it, blurred; the shared solid fill when Windows' transparency effects are off. Values come from `snaprkaps_core::glass`. |
| Motion | The strip drops in; none when Windows' animations are off. A still window draws nothing. |

Eraser and stickers (SNAPR-007) have a place after Crop in the drawing. They are not in the app until
they work; add them to `deck::TOOLS` then.
