# Lantern Vale visual review

Review actual desktop game captures, at play distance, unassisted by concept art. The examples are style references, not designs to copy.

| Reference evidence | Rule for the game | What not to copy |
| --- | --- | --- |
| The red dungeon uses distant warm light behind a darker, individual boss silhouette. Enemy joints and the attack remain readable. | Separate actors from the midground with directional light and a clear value difference. Keep effects out of faces and off safe movement paths. | The boss, its icons, the arena layout, and the reference's heavy red atmosphere. |
| At normal view distance, individual stones, cloth edges and metal highlight behavior can still be distinguished. | Model convincing proportions first. Stone stays rough, cloth stays matte, and polished metal has small directional highlights. The ground contact must follow the actual body. | Oversharpening the whole frame, constant bloom, or one uniform shiny material. |
| The reference gives health and the current attack clear, separate positions while still showing the arena. | Review UI and world art together. Keep the action readable with effect layers disabled. | Mobile purchase overlays and clutter; filling the whole middle of the screen with text. |

## This pass: native outdoor rendering

The main actor’s boot, hip, shoulder and head landmarks drive a soft ground shadow on Enhanced. Low keeps a short, inexpensive contact, with no new texture, material pass or screen overlay. Leaf backlights and bronze edges respond to the scene light instead of getting the same color boost as cloth. The world and HUD are not treated as a single image.

At review, compare daylight market, quay and open-ground views. Reject a result that hides bare ground, obscures attack shapes, or makes polished metal read as emissive. A working renderer is not an asset fidelity signoff: the existing character and building meshes still need a separate authored modeling and animation pass.


## V68: Stone & Shadow visual acceptance

- The default Western Shrine camera, rather than an isolated beauty render, is the first judgment. Compare actual V67 and V68 native captures at the identical resolution, view, clear-air setting, and graphics preset.
- The north wall must read as a connected valley of faces, shoulders and mineral layers, not a row of clones or cut-out triangles. Foothills have shorter silhouettes; use atmospheric perspective only for the distant divide.
- Dirt, dry stone, unglazed tile, paper, dyed fabric, skin and metal should respond differently to light. Do not hide one bad material with saturation, sharpen, glow, depth of field or a color overlay applied to the entire screen.
- Show characters at play distance and in C Inspect. Neither a handsome close-up nor a large weapon alone proves convincing proportions in motion.
- Keep danger outlines readable over lit ground and dark stone, with Quiet Effects and Low. Lower effect density is cosmetic; hit areas and gameplay timestamps remain authoritative.
