# Rebuilding the courier assets

The game uses only the checked-in packed assets; no Node, Python, downloads or web runtime is required for play.

Use the [Ara source revision](https://github.com/gustavtk/3d-gen-TU/tree/3d78dcad462feeeb64db7fe667a7c34105a10a45) in a separate directory with its locked dependencies (Node 24, npm ci) and its documented MakeHuman CC0 assets installed in public/assets. This export used the public packs from [Ara](https://ara3dgen.com/) in that layout. The source recipes are courier.json, lin.json, wen.json and porter.json. From the game root, with ARA set to the absolute Ara checkout and a fresh staging folder:

```sh
mkdir -p staging
node --import "$ARA/node_modules/tsx/dist/loader.mjs" "$ARA/scripts/export-cli.ts" --params tools/courier.json --formats glb --out staging
for npc in lin wen porter; do
  node --import "$ARA/node_modules/tsx/dist/loader.mjs" "$ARA/scripts/export-cli.ts" --params "tools/$npc.json" --formats glb --out staging
done
node tools/bake_courier.mjs "$ARA" staging/wayfarer.glb assets
node tools/bake_villagers.mjs "$ARA" staging assets
```

The bakers use Ara's locked Sharp, Three.js and meshoptimizer. Keep the supplied crane-brocade.jpg and courier-kit.jpg in assets; these are **input** materials. They do not need regeneration. The GLBs used for this build had SHA-256 d85b4ab97f9c3ab190cb5ea036758f78b32f36aac1afdd56aaaabe4da93e23e8 (wayfarer), with settlement inputs listed below. Asset-pack revisions or different image-codec versions can change hashes.

VHR1 packs 66 parent-ordered joints, inverse bind transforms, six sampled local rotation clips with root translation, a shared weighted bind mesh and two index levels. Per player, the core mesh is 19,754 triangles on Enhanced or 7,857 on Low, plus school-specific attachments. Idle, run, strike, block, recoil and crouch are procedural source clips, not motion capture. The run phase follows displacement; dash blends into a low stance. The robe uses skinning, not a cloth simulator. Check running turns, the C portrait, attack and guard, and both detail levels after changing the source geometry.

## Settlement roster

SHA-256 of the three GLB inputs:

- lin: `b4e187c36e215c5c87ec0a0a06163b740f92e384c22b669f6a36a3e18672e152`
- wen: `8ac646346e0b33a7cc483e793b48f54e56bf306bda2866c74bbc6146b649dc87`
- porter: `284ed7848721df0b4968ae2be024feeaf5f02a237462b39b97658b8263b8fd38`

The VNP1 format stores a neutral pose and two index lists per adult body. At load time only the active quality tier is expanded. Each packed vertex contains two joint indices and one blend weight. Each actor has upper-body and gaze articulation, an independent upright hand socket, and optional equipment layers. The porter adds six leg joints. A two-link knee solve and a 31-world-unit stride use the walked distance instead of wall-clock time. Idle motions and the goods shown differ by role. Characters do not have independent faces for every background role: Wen, Mei, the stewards and keepers share one base; Ren and the basket carriers share another. None of this requires a new network entity.

| Rendered role | Enhanced triangles | Low triangles |
| --- | ---: | ---: |
| Lin | 9,233 | 3,966 |
| Wen | 9,891 | 4,354 |
| Mei | 10,091 | 4,454 |
| Keeper or steward | 9,923 | 4,370 |
| Basket carrier | 9,262 | 3,815 |
| Ren | 8,846 | 3,799 |

The texture atlas is shared, 1536 × 1024 on Enhanced and 768 × 512 on Low. To check an export, run `cargo test --release --locked --bin lantern-vale villagers` and inspect `--market` and `--adventure` on both settings. The older VAM1 raider remains separate; only that legacy conversion uses Python, NumPy and Pillow.

## Combat animation in v0.19

No extra external export step is required. The idle and run clips still come from the packed courier rig. In combat, `forms.rs` applies body-space translations, turns and independent wrist targets after the base pose; a two-link solve compensates for the shifted pelvis while keeping the ankle contacts. Normal strikes cycle through three poses. Primary arts and second arts use different signatures and respect the server's eight- and twelve-tick visual windows. Since the server applies player damage immediately, the first displayed attacking frame is extended, followed by the follow-through and recovery. Physical movement and damage remain authoritative world state. Garments are still skinned rather than simulated, and the two hands are not constrained to a single rigid object.

The Iron Warden uses its own runtime mesh, not a new binary asset. The same 17 articulated parts use 6,534 triangles in 18 batches on Enhanced or 3,670 in 17 batches on Low. The visor, buckled mantle, battered plate and octagonal stamp use original geometry and a local pitted-iron texture recipe. The UI badge is a 192-pixel crop of the rendered model. The Warden samples the authoritative warning and holds its wind-up until the last few ticks. The explicit contact pose is entered when a recently observed, near-complete warning disappears, followed by a brief local recovery. A dropped connection or an unseen warning cannot be treated as a confirmed impact by this animation; it never causes damage. The Vaultkeeper remains a separate, older figure.

Run `cargo test --release --locked --bin lantern-vale art::humans` for the mesh budgets, locked ankle contacts, technique signatures and warning transition tests. Inspect `--trial --school mist` and `--trial --school stone` with and without `--low`; compare the positions during J, K, H and G. No machine-frame-rate claim follows from these mesh budgets.
