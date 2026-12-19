# Playable build gates

Each phase addresses up to three connected weaknesses in the live game. Preserve working gameplay and the Rust engine unless an implementation constraint justifies a change. Do not substitute concept art, prototype data, or non-interactive scenes for a feature. Create original assets through the existing pipeline or document the license and result for any assets brought in.

Before handoff: build the actual release, play the changed route or system, and fix critical regressions. Compare native imagery from the same scene, camera, preset, and resolution. Run the relevant save, control, bounds, and performance checks; say which runtimes and devices were not verified. Keep dangerous ground footprints accurate and HUD instructions sparse enough to see the combat.

# Lantern Vale: implementation roadmap

## Verified starting point: 0.8

This is a native Rust desktop game, not a browser project. The existing Macroquad/miniquad client draws true 3D and a responsive immediate-mode HUD. The library owns a 20 Hz simulation shared by solo and the separate TCP server. The client uses baked character poses, a cached sun map, hand-authored geometry, and Low/Enhanced presets. The current save file stores solo quest, currencies, tonics, and one equipment reward. The existing automated suite has 19 tests; Linux was run natively, Windows built but not run, and macOS targets type-checked. The supplied server is for trusted, private play.

| Area | Working now | Partial, placeholder or absent |
|---|---|---|
| Exploration | One connected starter map with roads, bridge, gate, village, market and arena | No other regions, weather cycle, secrets, gathering, mounts, routines or cross-region travel; market extras are scenery |
| Controller and camera | Keyboard movement, basic click steering, dash, orbit/zoom, exterior camera collision | Click movement has no route finding, local avoidance, or reliable stuck detection under asynchronous snapshots; near-roof intersections are limited |
| Combat and AI | Three classes, distinct arts, melee, lock-on, dash, telegraphs, two-phase Warden, private shared combat | Range without authoritative cover tests, enemy direct pursuit crosses props, limited moves/AI, no combos, parries or competitive rules |
| Progression and narrative | One short quest line, NPC dialogue and merchant, quest XP, silver, tonics, Warden Seal | No inventory schema for real item lines, build choices, crafting, class trees, rich quests, groups or endgame |
| UI | Title profiles, school choice, responsive HUD and controls, journal, equipment pack, display settings | Minimap isn't a navigable world map; no party panel, item comparison, social interfaces, or full onboarding |
| Multiplayer | Bounded framed TCP, server authority, local two-client integration, Loopback test evidence | No accounts, authorization, durable characters, reconnect/resume, chat, groups, market, deployment observability or public transport controls; session cancellation and snapshot pacing need work |
| Rendering and performance | Baked mesh animation, scalable quality, static batches, two visual styles, actual Linux captures | Not production-quality assets, no streaming, no proved minimum hardware or measured Windows GPU frame pacing, limited audio/cinematics |

## Build order and exit criteria

1. **Foundation (0.9 playable slice implemented):** reliable route/obstacle handling, consistent server-side combat geometry, live map based on real state, responsive connection cancellation and measurable network/session behavior. Verify with deterministic collision/navigation tests, private loopback integration, native visuals and Windows package.
2. **Gameplay (0.10 first chapter implemented):** one authoritative combat chain with guard/counter timing, class choices that change play, data-driven skills and item records with migrated saves, varied enemy patterns, and a complete boss/reward loop. Validate all three schools and multiplayer parity before expanding scope.
3. **World:** connect a real second region (travel/checkpoint, distinct NPCs and resources), a branching quest and repeatable event. Establish weather, day/night, exploration and environmental interaction without rendering regressions.
4. **MMORPG systems:** durable server accounts and inventory first, then parties and cooperative instance entry. Litmus: two clients can progress, reconnect and finish one instance. Add guild/social moderation, competitive separation and economy ledgers before raids, ranked PvP, public trade or large-scale hosting.
5. **Presentation:** character/environment art, camera, animation, UI progression/social changes, sound and accessibility tied to the working mechanics. Measure Low on real target hardware and capture the native game instead of mockups.
6. **Production:** migration and backup restore tests, resilience and observability, performance across OSes and real networks, abuse controls, balance and external comparative playtests. Keep testing distinct from claims of capacity or quality.
7. **Player trust:** no purchasable power, loot-box progression, or checkout in prototype. Only evaluate cosmetics and expansion content after the fair core loop and moderation are proven. No public deployment by default.

Keep each pass playable, backwards-compatible where the evidence supports it, and packaged with tests and limitations. Missing systems stay labeled missing. Long-term scope includes substantial art/content and cannot be closed by a single patch, score, or screenshot.

## Current checkpoint: 0.10
The first chapter now has guided spawning, real defense and strike-chain choices, a tested boss clear, and a persistent offense-versus-health oath. The next dependency is more playable content: a distinct connected region, a second encounter with different counterplay, and server-owned persistence for shared play. Matchmaking, trading, guilds, large raids and public deployment are not implemented.

## Current checkpoint: 0.11
Windglass is a connected eastern-side expedition with its own illustrated native geometry, keeper, directional attack, beacon, and earned qi-regeneration reward. The old foliage cards have been replaced with branched pine silhouettes; Raiders and Windglass Sentinel have new attached 3D costumes over the existing body rigs. Remaining graphics gap: purpose-built humanoid models and rigging, terrain/material transitions at close range, and animation quality. The updated work order puts these graphics tasks first.

## Current checkpoint: 0.12
The menu and gameplay interface now use a lower-chrome layout with an icon dock and staged entry, the follow camera is closer, roof and stone relief materials respond to light, and Jade Blade has new fitted costume geometry. This improves the current slice; replacing base faces/bodies and authored motion is still open.

## Current checkpoint: 0.13
Moonwater Quay is an actual connected exterior harbor district with five distinct buildings, shared movement/collision footprints, a noncombat rule, and a persistent one-time ledger errand. River material, three school silhouettes, and a front-facing portrait camera were improved. Interior gameplay, custom base faces and body rigs, and expanded authored motion remain open.

## Current checkpoint: 0.14
Pause feature growth in favor of one grounded visual target. Moonwater has weathered plaster/masonry maps, aged roof tones, darkened waters and more credible quay details; same-camera native shots track how far the test is from the goal. Do not treat this as the approval of a finished art direction. Highest remaining gap: prototype bodies, faces and motion, plus locally authored architectural and natural silhouettes.

## Master brief coverage checkpoint: 0.15

| Brief area | What currently works | Not yet implemented / next acceptance test |
| --- | --- | --- |
| 1 / 18–20 Audit, disciplined execution, final quality | Read-through audit, roadmap, native builds and per-milestone tests | The commercial quality and comparison target are still open; do not use these playtests as a rating |
| 2 World | Connected Reed Road, Jade Pass, Moonwater and Windglass | No continents, dynamic weather, world events or believable persistent NPC schedules |
| 3 Combat | Guard/parry, dash, hit combo, arts, two encounter families and physical cover | More enemy roles, skill chaining, genuine interrupts and extensive human balance trials |
| 4 Classes and progression | Three schools, two mutually exclusive combat masteries that save, plus oaths and qi resonance | Multi-node skill trees, weapon mastery across loadouts, advanced classes and multiple gear builds |
| 5 Itemization | Tonics, Warden Seal, optional oath, one-time local rewards | No procedural loot ladder, sets, crafting, sockets or visual equipment progression |
| 6 Enemies and bosses | Roaming raiders, phased Warden, Sentinel with lane/pulse counterplay | No group tactics, raid coordination, or advanced threat management |
| 7 Quests | Finishable chapter, Windglass expedition and harbor ledger quest | No faction campaign, branching dialogue or daily/weekly systems |
| 8 / 9 Dungeons, endgame, PvP | One dungeon encounter playable alone or in the private shared world; local boss practice | No instance matchmaking, raids, ranked PvP, or endgame rotation |
| 10 / 11 Social and economy | Private shared sessions and NPC trade | No parties, guilds, chat, player trade, market, gathering or crafted economy |
| 12 Graphics | Native 3D, tiered materials, static sun shadows, revised costumes and distance-driven locomotion | Still prototype base faces, actual animation quality and environment density; needs matched real-device art review |
| 13 Interface | Native title, action HUD, atlas routing, journal/pack, mastery menu and settings | Character creation, accessibility, UI for unimplemented social systems and more user testing |
| 14 Network | Authoritative private TCP world, real two-client loopback tests | No persistent shared identities, relog, trusted public transport or account operations; do not deploy on public internet |
| 15 Performance | Two graphics presets, short native-renderer timing samples | No Windows GPU frame target, streaming, large-map costs or production profiling completed |
| 16 Immersion | Interactable NPCs, district travel and beacons | No mounts, swimming, fishing, housing, pets, exploration achievement system |
| 17 Monetization | No paid gear, purchases or power advantage | No store or business model implemented |

**v0.15 acceptance:** earned mastery is exercised by normal chapter progression, affects authoritative combat and survives a real save model round trip. Motion traveled maps to stride phase, resets on teleport, and fades to the existing idle pose. The Moonwater tea guild uses a different arcade and roof silhouette, not another recolor. Next higher-value requirements are a real gear/loadout path and better base character and environment assets; public economy/social work depends on durable private identities first.

## Current checkpoint: 0.16
Lantern Vault adds a real dungeon-like ruin, an alternating cross attack with safe diagonals, and a saved Ward Pendant with a real damage-versus-qi tradeoff. The game still has no durable shared accounts, instanced matchmaking, guilds, PvP or player markets. Package and test the existing native prototype as such.

## Visual checkpoint: 0.17
Jade Pass is the first district brought through a combined architecture, rig, interface and renderer pass. It has new shrine, inn, shopfront, market and gate geometry rather than a shared modular shell. The player uses a newly authored skinned body and clothing with a lower-triangle version. The HUD exposes local streets, nearby interactions and quest routing. A corrected sun-map depth test reduces ground and roof artifacts, and reworked mountain ridges improve the skyline. Low reduces pixel work but keeps text native; static batches outside the view are skipped.

Keep this district as the benchmark for the next art pass. Expand NPC and enemy profiles, animate the town beyond fixed vendors, measure the full traversal on entry-level hardware, and observe real first-time players. This release does not establish photorealism, a minimum hardware spec, a competitive player rating or completion of the full MMO. Durable authenticated private character progress and reconnect are still the next major systems dependency.

## Jade Pass slice: 0.18

Kingfisher Post connects the existing market to a real local quest. The player takes a single parcel from Mei, then chooses Ren’s inn or Wen’s dye house: different rewards, gratitude lines, and dressings in the scene. That choice persists in a solo save; shared progress still ends with the session. The new dialogue gives a route instead of pretending a route selection completes a quest.

Distinct role meshes, merchant chores, carrier pigeons, and a porter’s walk-and-pause circuit replace the frozen crowd at this location. These are bounded authored loops, not a simulated population. The next gameplay quality gate is a larger connected route with different activities and harder choices; authenticated server-owned persistence and reconnect remain a separate dependency.

Native visual review: a distant NPC nameplate may still project through a building. A later visibility pass should distinguish in-world labels from map landmarks and test readable focus positions from both street entrances.

## Iron Warden combat slice: 0.19

The workshop combines a new court, the articulated Warden, authored player combat poses, trace-linked effects, three distinct second school arts, and a comparison panel for three school-neutral relics. The normal campaign earns access to the relics through the Warden Seal; the workshop grants a no-save rehearsal and can be reset with F7. The same authority controls cooldowns, cover, rewards and item tradeoffs outside the workshop.

Use this as a playable quality benchmark, not proof that the rest of the world matches it. Remaining gaps include class progression and broader loot tables, character variety beyond this cast, encounter diversity, authored audiovisual polish across zones, native Windows GPU evidence, and durable authenticated shared progress.

### Direction after the solo slice

The solo arena reference sets a standard for encounter presentation: an imposing foe, readable mechanics, material contrast, and truthful stakes. It is not the design for the outdoor world. The main game's differentiator should be what changes after players act, not how many checklist icons appear.

- **Living roads and territories:** prototype a shared supply disruption at Reed Crossing. A success or failure should change at least one safe route, one merchant stock or price, and one NPC assignment for the same period. A roaming outdoor boss should use its own route and contest rules, independently of the timed solo encounter. Start with observable before/after state in one region rather than several inert zones.
- **Skill and identity:** extend timing, spacing and counterplay instead of inflating stats. Each school should ultimately support multiple viable relic/weapon and mastery combinations with distinct motion, earned visual identity, and a reason to trade one strength for another.
- **Politics that persist:** durable invited identities and an auditable world/economy ledger precede guild ownership, alliances, or territorial stakes. Start with bounded influence and non-permanent incentives so a dominant group cannot permanently lock others out of basic play.
- **Endgame that evolves:** develop parties and a repeatable cooperative encounter next; only then expand to raids, wandering bosses, seasons, or ranked PvP. Each needs a distinct gameplay rule or world consequence, not the same solo Warden with an extra multiplier.

## Living-world checkpoint: 0.20

Reed Crossing is shared world state independent of the quest journal and solo boss score. Real carried bundles fill the east depot within a common deadline. Restocking moves the crew to the landing, enables skiff travel and lowers Wen's tonic price; a shortage keeps the main bridge open while removing the optional crossing and raising the price until the shift resets. The authority and UI agree on the phase and prices.

This proves a small consequence loop, not permanent territorial politics. Remaining dependencies: durable invited profiles and auditable world saves, multiple non-identical events with persistent choices, a separately roaming outdoor boss, NPC day schedules, and the economy/party systems needed before competitive guild ownership. Avoid making every outdoor activity another timed collection run.

## Living-world checkpoint: 0.21

Highland Springs has an outdoor Storm Antler patrol on a real walkable loop, independent of the Iron Warden's solo timer and Reed Crossing's supply shift. Players voluntarily join the hunt; the narrow charge and ring leave different counterplay, landed third strikes interrupt windups, and the first eligible win awards the Storm Pearl. It is an authored field encounter, not a permanent raid tier or ranked mode.

Saved private servers now bind players to specific invited slots, authenticate the connection, checkpoint progress before acknowledging rewards, and resume completed market outcomes only while their original windows remain active. Transient guest hosting, unsaved fights, and chat remain separate. Persisted slot identity is a prerequisite for parties, territorial ownership, the item economy and a cooperative dungeon, not a stand-in for those systems.

## Party and expedition checkpoint: 0.22

Silk Gate is developed as a distinct instanced co-op skill check for an invited private host: consent to group, separate player slots and visibility, two simultaneous roles before the fight, then readable attacks and a personally earned one-time tradeoff relic. It does not reuse the Warden timer, give passive rewards to every lobby member, or save unfinished runs. Preserve the private authority model and validate a real two-client run and reload before claiming the checkpoint complete.

The master plan remains open. For the world and politics pillars, the next high-value work is persistent gathering and material sinks, believable NPC schedules tied to actual market outcomes, and a transaction history safe enough to build trade and guild influence on. Large-scale raids, world politics, significant character/art replacement, mature networking, audio and target-device profiling remain production milestones.

## Reedbank Works economy staging: 0.23

A close-to-spawn gathering and workshop loop gives regular players a reason to revisit a place without adding another boss: shared patches regrow, crafted compresses actually restore health, and Wen pays silver for a limited lantern order. The active character sees its own short receipts, the server checks proximity and stock, and a stale request cannot repeat a transaction. The workshop is self-service as Potter Yue moves between bench and kiln. This is a resource faucet and two material sinks, not player-to-player trade, territorial control, a player market or full scheduling across NPCs.

Finish the complete ordinary path and two-player dispute proof before moving on: real nodes and timings, actual healing and stock changes, commission race, forced host restart, and the same layout at compact sizes. The stage is kept separate from the verified 0.22 distribution while under active development.

### Next acceptance gates

1. Give the workshop loop a meaningful district consequence before adding more materials. Test a stocked versus backordered setting that changes at least one actual NPC decision, a route, or an offer while leaving baseline play available and protecting against item duplication.
2. Add a consensual, recorded exchange between invited players only after atomic debits and credits, rejected or cancelled offers, and restart recovery have repeatable tests. Start with bounded material quantities, not public trade, marketplace currency or real money.
3. Add deeper school builds and one distinct endgame activity after the progression and character tests can distinguish two viable roles. A small closed competitive mode must not affect PvE progress or transport authorization.
4. Test ordinary Windows launch, close, scaling and frame times on the target laptop. Confirm Mac runtime before presenting it as a tested platform. Each major district still needs matched normal-camera, close-up, animation and sound review.

## Jade Pass Exchange checkpoint: 0.24

The economy grows from NPC commissions into bounded, two-person barter. Earn materials using normal routes, see immutable terms, opt in as the recipient, and settle both real inventories with mirrored private receipts. There is no idle escrow, currency transfer, global auction system, offline offer or real money. The physical exchange uses the live market map and the same collision for navigation, camera and proximity checks.

The critical gate is not whether two tables render. Verify two independently invited peers, receipts on both sides after an abrupt restart, inability to repeat an accepted offer, refusal after a changed bag or loss of eligibility, and private terms from a neutral client. Separate headless transaction proof from actual native compact and large-window interaction. Keep the full game plan open; this settles only direct barter, not territory, guilds, raids or PvP.

## Lantern Companies and stewardship staging: 0.25

The first Company loop is charter → leader invite → informed acceptance → persistent roster → two distinct members' earned Wen commissions → time-limited civic stewardship. Membership belongs to authenticated stable slots, not a lobby connection or a display nickname. The steward is a public world fact and lowers the real base tonic price for any visitor, then expires. A Company roster, invitation, or receipt stays private. This is a bounded, nonexclusive consequence, not permanent territory control or a combat system.

Keep the proof separate by layer. Native UI must affirm a created roster, consent and reload. Authoritative tests must show two real legitimate contributions, an outsider buying at the discounted price, both commerce and stewardship surviving one atomic write, and dry expiry or loss of quorum returning the original price. No prototype score substitutes for those outcomes or for a real Windows/laptop profile.

## Visual quality checkpoint: 0.26

After user feedback, prioritize how the existing playable slice looks over adding another system. Use matched 1280 × 800 native captures with fog off, unchanged map progress, and the same effective camera lens. Verify the public systems still work; compare readable characters at normal distance and a separate normal-camera portrait. Keep the direct window-rendering fallback and do not let supersampling or FXAA blur native buttons or combat warnings. Low must retain the silhouette and art logic while skipping expensive shading. Label results as Jade Pass work rather than a global visual replacement.

The next graphics acceptance gate is real target-machine review (frametimes during movement and combat with the latest assets), followed by related palette, mesh and animation work beyond the starter district. No comparison to a finished commercial MMO or certification of minimum hardware follows from a cloud screenshot.

## Moonwater, school identity, and combat presentation: 0.27

The harbor expansion is a new district art pass on the original collision and quest. Check the entrance, central streets, and the waterfront separately. Treat optional decorative camera blockers as camera geometry only and leave authoritative movement unchanged. Keep reflective detail out of the compiled Low shader.

The three schools now have distinct sculpted variants and school-specific hair and kit on the same supported animation rig. The front-facing camera can move from outfit to face without cropping through the body, and native portrait assets must be rebaked from the final models. The server still decides all damage, moves, resources, and guard timing; the combat ink renderer interpolates only within the latest visual tick. Its bounded transparent batch cannot consume the boss telegraph or change an attack's footprint. The local motion setting must preserve actionable warnings and load older preferences correctly.

## Iron Warden combat presentation: 0.28

The furnace court, sentinel, and player warnings tell one story without remapping the arena collision or rewriting the fight. Keep the player and boss readable together, keep the exact damage disk visible beneath skill particles, and give the warning a readable label and spatial status in the desktop HUD. Reduced motion cannot hide the authoritative border. Boss and player art are native meshes and the UI portrait comes from the boss's actual render.

The direct duel is a separate local rehearsal, with the same encounter logic, initiates without a loadout modal and resets on F7 without opening or writing a campaign profile. The gear workshop remains available. Verify both health phases, a legitimate win, Silver/Gold clock semantics, restart and save isolation through the native client. Multiplayer world behavior and durable progression remain unchanged.


## Grounded art checkpoint: 0.29

The market, school faces, villagers and Warden use concrete asset changes, not a filter over the old frame. World-space runoff appears on relevant materials, Enhanced samples the retained licensed sky photograph, and the dressed slate/iron response narrows specular strength. Low frees the Panorama when changing graphics tier. Static scanned stones are placed outside the collision map; the terrain and visual weathering do not move road or physics geometry. Verify the same-camera comparison, portrait luma/eyes, low/Enhanced Mesa outputs and a real market walk to guard against alterations in gameplay paths or lost shaders.

## Windglass benchmark scene: 0.30

Windglass is a focused art and rendering benchmark, not a claim the whole game beats any commercial MMO. Keep aligned collision for both galleries, actual silhouette readability during both warnings, and the real route from Suyin through the Sentinel and beacon. The boss is a separate articulated model rather than an outfitted raider.

The focused sun map uses the spare BA channels of the existing RGBA render target. Its depth is rendered at scenery bake (or quality change), with the coarse RG projection preserved. A narrow world-space blend uses both samples only at the boundary. The no-extra-texture design keeps the same sampling binding count and fixed memory footprint as the former 2048² shadow map. The optional 1.25× 3D sampling mode deliberately spends extra pixels and is capped. Low stays independent. Treat measured silhouettes and in-game capture as acceptance; no laptop performance or commercial quality score follows from software-rendered proof.

## Animation presentation: 0.31

The client advances run phase using displayed displacement. The support
foot's toe travels back by the same distance while it carries weight.
When motion stops, a one-shot settle plants the free foot before releasing
the loaded one. The camera still follows the normal player position and
the server still owns direction, range, damage, and movement.

`ActionClock` supplies at most one fractional server tick for visual
interpolation. Each new authoritative effect key resets that fraction.
Footstep scheduling shares the rig's touchdown phase, rather than playing
on a separate distance counter. The Enhanced sole patches follow the
animated soles and fade with clearance; Low omits them. No new models,
textures, wire fields, or saved parameters are required for footwork.

## Moonwater sparring camera: 0.32

`--sparring` constructs a fresh local world with only a human rival active
in the quay. This is not a network action or a lasting rule change to the
city's sanctuary. F7 rebuilds that solo world from scratch. No progress is
saved from this mode. The participant health rail and action names read
the actual local simulation, not a playback script.

The side camera dynamically widens for a separated opponent or a narrow
window while keeping the new character and contact foot visible. The
guard ring keeps its authoritative area. The comparison and demonstration
clips are screen captures from the native client, not renders from an art
tool.

## Oathroad encounter and guidance: 0.34

The first-chapter guide card reads the existing quest state. Talk still
sends the regular interaction action. Guide uses the normal walkable-route
planner; it adds no quest credit and cannot attack for the player. The
clickable skill deck and existing keyboard shortcuts remain usable.

Raider role is derived from the existing fixed foe slot and its home, so
no new wire or save fields are required. The very same interaction and
combat path is exercised in the campaign and in the no-save local
`--reed-raiders` rehearsal. Update client and host together so older clients
do not show a line attack as a circular warning.

## Native depth grounding: 0.35
The Enhanced/Cinematic scene already renders to a color and depth target.
The final scene resolve reads the existing sampleable depth attachment
before drawing HUD or text. The color and depth textures use identical UV
orientation. Paired depth taps measure a nearby concavity: projected depth
is linear on planar faces, so their average is taken before eye-space
linearization. A high-precision depth sampler is necessary to avoid bands
on shallow pavement. Low bypasses the contact filter. The small vendored
Macroquad patch leaves render-pass ownership of the attachment intact.
