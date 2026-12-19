# Asset credits

- Human base meshes, skins, eyes and rig are derived from [MakeHuman](https://www.makehumancommunity.org/), provided under CC0 1.0. Characters were exported with the [Ara 3D Gen pipeline](https://github.com/gustavtk/3d-gen-TU) at source revision `3d78dcad462feeeb64db7fe667a7c34105a10a45`, using its built-in garment and motion generation. See the upstream [asset licensing notice](https://github.com/gustavtk/3d-gen-TU/blob/main/scripts/ASSETS_LICENSE.txt). Human atlas and animation data in this distribution were baked from the generated GLBs for the game.
- [Cobblestone Floor 001](https://polyhaven.com/a/cobblestone_floor_001), [Grass Path 2](https://polyhaven.com/a/grass_path_2), [Roof 09](https://polyhaven.com/a/roof_09), [Rock Face 03](https://polyhaven.com/a/rock_face_03), [Stone Brick Wall 001](https://polyhaven.com/a/stone_brick_wall_001), and foliage maps from [Fir Sapling](https://polyhaven.com/a/fir_sapling) are from [Poly Haven, CC0](https://polyhaven.com/license). The foliage alpha and diffuse maps were combined into a smaller atlas for the game.
- [Cloud Layers](https://polyhaven.com/a/cloud_layers), [Namaqualand Rocks 01](https://polyhaven.com/a/namaqualand_rocks_01), [White Rough Plaster](https://polyhaven.com/a/white_rough_plaster), and [Medieval Wood](https://polyhaven.com/a/medieval_wood) are also [Poly Haven CC0 assets](https://polyhaven.com/license). The sky was tone-mapped from the HDR source, and the photogrammetry mesh was simplified and repacked to two in-game detail levels.
- The foliage sprig alpha/color maps and the bark material used in the new pine silhouettes come from [Poly Haven’s Pine Tree 01](https://polyhaven.com/a/pine_tree_01) by Rico Cilliers and Rob Tuytel, under [CC0](https://polyhaven.com/license). The game remaps the original atlas to its isolated twig and supplies its own trunk and branch geometry.
- Roof 09 and Cobblestone Floor 001 normal data is also used from the same [Poly Haven CC0](https://polyhaven.com/license) assets.
- Weathered façade and retaining wall materials use the diffuse and normal maps from [Plastered Stone Wall](https://polyhaven.com/a/plastered_stone_wall) and [Old Stone Wall](https://polyhaven.com/a/old_stone_wall), provided by [Poly Haven under CC0](https://polyhaven.com/license).
- DejaVu Sans and DejaVu Serif are used under the bundled permission notice, `assets/DejaVu-Copyright.txt`.
- The graphical runtime uses [Macroquad](https://github.com/not-fl3/macroquad). This is original game code and scenery, not an affiliation with the publishers of any referenced game.

## v0.17 courier and village clothing

The playable courier was exported afresh from [Ara 3D Gen](https://ara3dgen.com/) using its [CC0 character assets](https://github.com/gustavtk/3d-gen-TU/blob/3d78dcad462feeeb64db7fe667a7c34105a10a45/scripts/ASSETS_LICENSE.txt) and [MakeHuman core assets](https://static.makehumancommunity.org/about/license.html). These exports include the fitted Mindfront wrap robe, Rehmanpolanski hair bun, eyes, lashes, brows, shoes, body rig and motion clips. The gaiters, mantle, cowl, carry case, shoulder strap, sash, hem adjustments, joint-weighted runtime and binary format are specific to Lantern Vale. The two input texture sheets `crane-brocade.jpg` and `courier-kit.jpg` were generated with OpenAI image generation for this project; they are not photographs or third-party game assets. See `tools/courier.md` for reconstruction.


## v0.18 NPCs

The Lin, Wen and porter adult meshes are separate exports from the same pinned [Ara CC0 asset collection](https://github.com/gustavtk/3d-gen-TU/blob/3d78dcad462feeeb64db7fe667a7c34105a10a45/scripts/ASSETS_LICENSE.txt). They use MakeHuman heads, bodies, hair and eyes, the Mindfront robe and Rehmanpolanski and Elvs hair pieces, plus Ara-generated facial hair, woven tunics, wrap skirt, trousers and earrings. The game's baker derives a neutral stance from Ara's idle frame and reuses the project's existing crane-brocade texture. The bamboo hat, load basket, merchant's vial, bound scroll, meal bowl, record tube, head coverings, sash, mantle, parcel and associated animated trade poses are original Lantern Vale work. See `tools/courier.md` for recipes and asset hashes.

## v0.19 combat poses and Iron Warden

The Iron Warden is original procedural geometry in `src/bin/art/iron.rs`, not a borrowed character, external mesh, or raider recolour. Its articulated harness reuses the existing `courier-kit.jpg` materials. The courier's attack, guard, and second-art keys in `src/bin/art/forms.rs` were authored specifically for this game and applied to the existing licensed rig. They do not use motion capture.

## Silk Gate audio

Lantern Vale's original short sound cues are synthesized offline by `tools/compose_cues.py`. The samples are bundled as 44.1 kHz mono PCM. No external recordings or music are used. The Windows and macOS builds use Macroquad’s native audio backend. Linux uses a bounded PCM worker with PulseAudio or ALSA output.

## v0.23 Potter Yue

Yue is an original adult character recipe using the [Ara / MakeHuman CC0 collection](https://github.com/gustavtk/3d-gen-TU/blob/3d78dcad462feeeb64db7fe667a7c34105a10a45/scripts/ASSETS_LICENSE.txt), including Rehmanpolanski hair. The sleeves, collar, head ties, pin, stained apron, pocket, tools, workshop props and schedule-driven motions were made for Lantern Vale. The clothing reuses the project's crane-brocade textile. See [tools/potter.md](tools/potter.md) for provenance, export instructions and mesh budgets.

## Jade Pass Exchange

The scale, weights, baskets, markings, private offer previews, and receipt hand-off pose were authored for Lantern Vale. The pavilion reuses the project's licensed building materials. The exchange audio is an original synthesized rustle-and-brass cue baked by `tools/compose_cues.py`.

## Jade Pass visual pass

The facades, carved birds, roof dressing, terrain layering and costume details use local geometry and the existing licensed render assets noted above. The school portraits are captures of the actual native actor models, not stand-alone concept renders. The enhanced post-resolve smooths scene edges separately from the HUD.

## Moonwater and school gallery

The waterfront architecture, wharf geometry, ship dressing, river shader, school face/body sculpt variants, hair meshes, and combat strokes were authored in Lantern Vale. The sculpt variants retain the original CC0-derived skin, weights, animations, and texture provenance above. Gallery assets are actual game renders. No third-party game content was imported for this pass.

## Iron Warden furnace and duel presentation

The furnace and exhaust, rebuilt Warden armor and weapon details, floor marks and combat ink are original Lantern Vale geometry and rendering. The boss portrait is rendered from that same native model. Building and armor surfaces reuse the sources credited above; no commercial game's assets are included.


## Grounded visual pass

The full-color sky uses the previously credited Cloud Layers photograph, with a retained native texture. Footslope outcrops reuse the previously credited Namaqualand Rocks scan. Jade Pass dressing, resident proportions, weathering, and Warden plate detail are original modifications of bundled geometry and textures.

The three complexion patches reuse adult CC0 MakeHuman skin sources from the project's pinned Ara library. See `tools/bake_faces.mjs` for the original texture filenames, source hashes, and deterministic crop layout. These are actual surfaces on the skinned 3D characters; their compact HUD portraits are native renders of the finished models.

## Windglass material masters

Enhanced uses the original 1024² diffuse and OpenGL normal-map files for [Old Stone Wall](https://polyhaven.com/a/old_stone_wall) and [Plastered Stone Wall](https://polyhaven.com/a/plastered_stone_wall), the same [Poly Haven CC0](https://polyhaven.com/license) sources already used by the 512² Low materials. No synthesized upscales or textures from another game are used.

## v0.32 Moonwater sparring and Jade Blade
The layered Jade Blade travelling outfit and its weighted garment geometry, the
forged jian mesh, and the Jade Blade body and hand pose tracks were made for
Lantern Vale. They retain the existing CC0 MakeHuman/Ara-derived rig and
character material assets credited above. Moonwater's added façade details
reuse the shared licensed stone, wood and roof surfaces; the localized wet
stone shading is an original renderer change.

## v0.33 school outfits and river
The new Mist Fan and Stone Staff garment meshes, portraits, fans, staff, and
body and grip poses are original Lantern Vale work on the same CC0 rigs and
woven materials credited above. The Highland spray, riverbank geometry and
water shader reuse bundled surfaces; no additional stock models were introduced.

## v0.34 Western Shrine and Reed patrol
The three Reed faces are derived from the pinned Ara/MakeHuman CC0 resources
credited above. See `tools/bake_reed_heads.mjs` for their reproducible native
bake. The role-specific clothing and motion, shrine garden, first-chapter
interface, and Lin's updated garment and gestures are original game work.

## v0.35 native scene depth and daylight
The fruit trees, riverside willows, ridge geometry, hero material atlas
updates and depth-contact resolve are original Lantern Vale work on the
game's existing licensed inputs. The source ZIP includes Macroquad 0.4.16
under its existing MIT or Apache-2.0 licenses; its local patch exposes
the existing single-sample depth attachment without taking ownership of it.

## v0.43 Silverpass

The customs galleries, drainage, raider wardrobe, HUD glyph housings and motion refinements are original geometry and vector work. The new Fox Guard, Mend and Ward cues are original synthesis in `tools/compose_cues.py`.

## v0.44 Daybreak

The 384×192 Low-preset cloud image is a reduced derivative of the credited Cloud Layers photo. Daybreak scenery and character details were authored for Lantern Vale, using its existing textures and mesh sources.

V77 Heron: original native Archer mesh refinements, hair and fitted garment pieces were authored for Lantern Vale. The complexion remains derived from the previously credited MakeHuman CC0 sources; the studio wardrobe, lens, and lighting were made for the game's live renderer. The supplied reference photograph is not shipped as an asset. The Moonwater sail geometry uses the game's already credited material textures.
