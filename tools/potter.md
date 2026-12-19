# Potter Yue · source and rebuild

No export tooling is required to play. The client embeds `assets/potter.vpt`, `assets/potter.jpg` and `assets/potter-mask.png`. The export is a separate adult character from `tools/yue.json`, not a palette variant of Lin, Wen, the porters or the courier.

## Credits

The underlying figure, face, eyes, eyebrows, hair, tunic, trousers, shoes, rig and neutral posture come from the same [Ara / MakeHuman CC0 asset collection](https://github.com/gustavtk/3d-gen-TU/blob/3d78dcad462feeeb64db7fe667a7c34105a10a45/scripts/ASSETS_LICENSE.txt) as the other villagers. The recipe selects a Rehmanpolanski bun. See [courier.md](courier.md) for the pinned exporter and [the game credits](../CREDITS.md) for the pre-existing `crane-brocade.jpg` textile input.

The costume additions, scheduling poses and workshop props are original Lantern Vale work. The baker adds head ties, a pin, sleeves, collar, belt, stained apron, pocket and tools. The procedural stain marks are seeded in the baker. The client constructs the wheel, turning hardware, clay profile, firing cup and three glazed pieces in Rust. There is no captured third-party game animation.

## Rebuild from the game root

Set `ARA` to the absolute path of the [pinned checkout](https://github.com/gustavtk/3d-gen-TU/tree/3d78dcad462feeeb64db7fe667a7c34105a10a45) prepared as described in [courier.md](courier.md) (Node 24, locked dependencies, CC0 asset packs under public/assets). Leave `assets/crane-brocade.jpg` in place.

```sh
mkdir -p staging
node --import "$ARA/node_modules/tsx/dist/loader.mjs" "$ARA/scripts/export-cli.ts" --params tools/yue.json --formats glb --out staging
node tools/bake_potter.mjs "$ARA" staging assets
cargo test --release --locked --bin lantern-vale art::potter
```

The reference intermediate `yue.glb` SHA-256 is `276237dd7163542c798932df89d8ebfdb69c8c2efb151fff760e1007983daf65`. The GLB, exporter and npm dependencies are development inputs, not part of this game. Different asset packs or image libraries may change export hashes.

## Runtime and review

VPT1 stores 18 rest landmarks, a two-influence weighted bind mesh and two triangle lists. Only one list is expanded. The runtime maps 16 transforms including wrists and the apron. The atlas is 768 × 768 on Enhanced, 384 × 384 on Low. Mesh budgets include the wheel, firing cup, pottery and contact patches:

| Tier | Yue | Maximum visible total |
| --- | ---: | ---: |
| Low | 3,993 | 5,319 |
| Enhanced | 9,145 | 11,329 |

Run `lantern-vale --works`, then repeat with `--low`. Face the west half of the market canopy: Yue shapes clay at the wheel, lifts the jug before turning, takes it to the firing cup, tends the heat, wipes her brow, rests and returns empty-handed. These are authored poses keyed to the host's 70-second workshop schedule. They do not consume inventory, produce player rewards, run on a separate client clock or model cloth physics. The self-service bench remains available throughout.
