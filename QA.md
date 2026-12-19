# Playtest 0.77 The Heron

- Final validation: 388 client checks including the guard edge and finite vertex weights passed, as did 236 simulation, host and integration checks (one existing slow opt-in). The launcher suite passed all 43 tests.
- V77 keeps V76's adaptive graphics, combat logic, profile schema and protocol 27. The wardrobe is an isolated preview; temporary cosmetic choices are not saved.
- The same Archer meshes and skinning are used in combat and in the portrait studio. A close-up inspector uses the denser face LOD even with the Low lighting shader; the walking world keeps its usual per-preset budget. The portraits for all three class HUDs were re-baked from the live models.
- Frame captures show the actual renderer from the front and side, and ordinary gameplay before and after. Both Low and full studio shaders compiled and rendered on Linux. The Moonwater sail replacement uses eight fewer triangles on each tested preset (10,082 Low / 18,848 Enhanced), with matching collision and routes.
- The photo supplied as art direction is not shipped and is not a texture. The face uses the existing MakeHuman-derived diffuse material with revised normal response and selective pre-light cleanup.
- A Windows x64 client and host were cross-compiled and PE/checksums checked. Native Windows execution, native Windows performance, and parity with the reference image are not claimed.

# Playtest 0.76 Open Roads

- Exact build: 618 Rust tests passed, 1 existing opt-in test skipped; all 42 launcher/package tests passed. Windows PE and archived checksums verified separately.
- The paired test used the Western Shrine, fixed camera, 1280×720 output, Enhanced, 96 sampled frames per version, the same three-thread Mesa software renderer and CPU affinity. These are **headless Linux software-renderer results**, not FPS on Windows or on a real GPU.

| Sample | Final 3D target | p50 | p95 | Last-frame static triangles |
| --- | --- | --- | --- | --- |
| V75 Enhanced | 1280×720 | 415.3 ms | 568.6 ms | 168,130 |
| V76 Enhanced Adaptive | 768×432 | 187.8 ms | 313.0 ms | 140,959 |

- This sample saw 55% lower median frame time. It includes both fewer tree meshes and the adaptive render path; it does not isolate their performance contributions. Both sample distributions still exceed a normal frame-time budget on the software renderer.
- Counts from the actual floor-pine mesh builder: Low 35→21 pines and 3,290→1,974 pine triangles; Enhanced 65→29 and 48,620→21,692. This does not include the unchanged mountain treeline. The west landmark plum remains, while the secondary plum was replaced by low planting in the same footprint.
- Native Linux captures verified the redesigned Warrior, Western Shrine, and wolf. Comparison panels use raw game pixels. Combat queue, dash facing, asynchronous save drain, and foot transitions have automated coverage. This release does not redesign the Archer or Magic faces, and does not modify the Bot Court action resolver or network wire format.
- The Windows x64 programs are unsigned cross-builds. Native Windows execution and hardware timings remain unverified.

# Playtest 0.75 Stone and Daylight

- Verification: 605 Rust tests passed with one slow opt-in; the 372 client tests passed again after the final material changes. All 41 launcher and packaging checks passed.
- V75 keeps V74's game logic, campaign and wire protocol 27. The cold kiln remains playable.
- New flagstone and forged-steel materials compile through the existing mesh renderer. No additional scene render target or external asset pack is required.
- Cinematic spotlight: Walk Bell Court. Low and Cinematic share the same route, with the existing collision unchanged.
- Windows executables are unsigned x64 cross-builds; native Windows and hardware frame-rate testing remain outstanding.

# Playtest 0.74 The Cold Kiln

- Built on V73. The Cold Kiln adds persistent sluice state, participant-only boss combat and one-time turn-in. The optional paired award records real Assault pounce damage and passive Guard interception and is retained through reload. An earned bond award is paid even if the wolf is resting at turn-in.
- A full automated input run tested acceptance gating, both sluices, repeated interaction, mid-quest save/load, actual wolf events against the guardian, payment and repeat-payment denial. A second test verifies bystander isolation and the no-save preview.
- Local native Linux visuals and interactions were checked. The Windows client and server are unsigned x64 cross-builds; native Windows execution and hardware frame times remain unverified.

# Playtest 0.73 The Bond Trial

- Final validation: 602 Rust tests passed, one existing slow test opt-in, and 40 launcher/packaging checks passed.
- Restored and verified the exact V72 source before editing. V73 adds authoritative combat follow-throughs for three classes, saved Lantern Wolf postures, a new companion HUD and Pack command layout, and a separately rendered trial arena with a revised wolf model. The regular Warden floor and world collision are unchanged.
- Real World input tests validate the two-strike Warrior sequence, Archer’s live two-target requirement, and early Ward absorption. Tests also cover wolf posture denial and cooldown persistence, old-save migration, deep guard tradeoffs, and an Assault/Guard paired clear versus the real Warden. Trial state, earned training aid and results cannot write campaign progress or add a second participant.
- Geometry budgets and warning clearance were tested on Low and Enhanced. The trial arena uses fewer triangles than the regular dressed Iron Court; the wolf model keeps its original polygon budget.
- V72 saves load with Balanced. Network protocol 26 requires the new build on both host and clients. Windows x64 binaries are unsigned cross-builds. Native Windows gameplay and hardware frame times have not yet been verified.

# Playtest 0.72 The Bell Court

- Final verification: 590 Rust tests passed, one existing slow test opt-in, and 39 packaging checks passed. Native input confirmed Elder Lin starts the Lantern Oath and sends the player out onto the existing route.
- Built directly on V71. The Western Shrine façade and forecourt were replaced instead of recolored: modeled open belfry, fitted bell, curved hips and eave undersides, timber joinery, porch, stone course and thresholds, and individually cut flags. Only the local opening art and local ambient NPC presentation changed. Existing collision, quests, combat, saves and protocol 25 were retained.
- Measured Jade district geometry: 11,257 triangles on Low and 15,945 on Enhanced, still within the existing 16,000 Enhanced cap. Geometry counts are not FPS. Required routes, existing building height coverage and the bell/court silhouette are tested.
- Native Linux screenshots compare V71 and V72 on the same camera, graphics preset and Fog Off. Across both presets, the screenshots show unretouched game geometry; only headings are added. Native Windows execution and real-device frame times are not verified.

# Playtest 0.71 Weathered Steel

- Final validation: 589 Rust tests passed, with one pre-existing slow test opt-in; 38 Windows packaging checks passed.
- Built directly from V70. Combat presentation, class icons, portrait assets, daytime materials, and Jade approach geometry changed. Combat mechanics, the Floodmarks quest, saved profiles, and protocol 25 did not change.
- The Warrior cuirass was refitted as staggered plates over cloth, with flatter pauldrons and a lower collar. School-specific gait was checked against the original planted feet and combat hand targets. HUD portraits are captured from the native models, on a fixed camera, downsampled with transparency and without detached weapon fragments.
- Low and Cinematic native Linux samples were checked for shader failure. The river samples the same moving sky function as the sky pass and uses near-shore absorption and sediment, not building reflections. The Jade paving/drains add no collision changes or new material batches; 144 fewer triangles on Low and 133 fewer on Enhanced than the replaced road detail.
- V70/V71 comparisons keep scene, graphics setting and camera fixed. Captures are pixels from the native game, with headers or crops added. Lower-end hardware frame times and native Windows execution remain unverified. Windows binaries are unsigned.

# Playtest 0.70 The Floodmarks

- 584 Rust tests passed, with one existing long test opt-in; 37 launcher and packaging checks passed. The client test suite was rerun after the final journal polish.
- V70 continues exact V69. The river survey instruments have server-side footprints, native art, clear ground approaches, and quest clues. The optional charter runs from Jade Pass through Moonwater, Windglass and the Lantern Vault.
- An end-to-end run used ordinary movement, two physical waygates and E interactions. It checked the locked first step, wrong seal order, a saved mid-charter reload, one-time payout and no-save rehearsal isolation. Navigation tests covered instrument clearance, locked gates and a shorter unlocked route.
- The native Linux client smoke tested the starting desk, the signed charter, and movement to its first waypoint. Captures are unretouched native game frames with captions.
- Existing saves and invitation files do not need migration. All hosted clients and servers must use wire 25. The Windows artifacts are unsigned cross-builds; native Windows execution and real GPU frame-time testing remain unverified.

# Playtest 0.69 The Waygate Road

- Final validation: 581 Rust tests passed, with one existing slow test left opt-in, plus 36 packaging checks. Two authenticated loopback clients verified separate portal unlocks and one consistent shared landing.
- Built directly from V68. Four physical waygates, two paired routes, and new approach courts and stone spurs. The gate art uses 3,022 Low / 3,662 Enhanced triangles across both pairs and spurs. The figures are isolated geometry counts, not FPS.
- Atlas navigation takes the real walkable path. Every origin and arrival passed route and clearance checks; Reed Bridge remains traversable on its existing centerline. Local simulation tested both directions, combat/cargo denial, simultaneous inputs, continued solo quest progression and restored ledger access.
- Native Linux client pressed E at real thresholds and observed all four destination landings. The Atlas was exercised by keyboard: selecting Moonwater drew the bridge route and Enter closed the chart and began walking. The Cinematic contact sheet uses unretouched native pixels with added location headers.
- Existing character saves and invitation files are compatible. Hosted play now uses wire 24; all clients and the server must be upgraded together. The Windows x64 client and server are unsigned cross-builds. Native Windows execution, two-physical-PC testing and real GPU frame times are not verified.

# Playtest 0.68 Stone & Shadow

- Built on V67. 571 Rust tests and 35 Windows package tests passed; 1 existing slow test remains opt-in. The full native client suite was rerun after the final harness refit.
- Same-camera native Linux comparisons at 1280×720 keep resolution, camera, Cinematic preset, and Fog Off fixed. The native client also rendered the opening and the actual Warden's Measure warning on Low. The before/after attachment is made from unretouched game frames, not a render mock-up.
- The northern skyline tests preserve Low 6,492 triangles / 24 batches and Enhanced 25,680 / 47. East pass and walkable routes did not change. Character tests cover facial boundaries, materials and the collar strap geometry without increasing its budget.
- Encounter boundaries and Quiet/Low cues were checked independently from the new dust and color. V67 saves, combat timing, damage, and private-host protocol v23 are unchanged.
- Archived Windows client/server are unsigned x64 PE builds with verified executable digests. Native Windows runtime and hardware frame-time testing still need a physical-machine playtest.

# Playtest 0.67 Warden's Measure

- Built on V66 Riverlight. 566 Rust tests and 35 Windows packaging checks passed; 1 existing long test remains opt-in.
- The new solo challenge tests performed real input parries in both Warden phases, defeated the boss, loaded the earned completion in a new world and redeemed the reward exactly once. They also verify the retry conditions, shared-host isolation and rehearsal no-save behavior.
- Native Linux captures cover the rebuilt Western Shrine on both presets, the class entrance and Reed Patrol. The shrine opening has matching collision and 11,982 Low / 15,990 Enhanced architecture triangles under the original caps. Enemy equipment preserves existing weapon reach and visual/contact limits.
- Windows x64 client and server were cross-built and the archive checked by executable architecture and SHA-256. Native Windows execution, real-device frame times and multi-PC online play remain unverified. Both preview executables are unsigned.
- Existing profiles load without migration. The extra earned solo quest progress is optional; hosted companions and protocol v23 are unchanged. See QUALITY-GATES.md for a repeatable Windows hardware and playability check.

# Playtest 0.66 Riverlight

- Built from the verified v0.65 source tree. No combat rules, character save format or shared-room protocol changes were made.
- 560 Rust tests and 32 Windows packaging checks passed. Existing opt-in Rust tests skipped: 1. Coverage includes class icon mapping and compact layout, compatible graphics settings, controlled combat FX, rig bounds, and the original environment geometry/collision gates.
- Native Linux release renders include Moonwater Waterfront in Low and Cinematic, the Archer class trial at 1280×720, and its compact Low layout at 640×480. Native Linux action tests exercised Archer's J/K/H casts; the release still requires native Windows and hardware-performance playtesting.
- The Moonwater region now uses 10,090 Low / 18,856 Enhanced static triangles, below the unchanged 10,300 / 19,200 limits. All three hero outfits remain below the existing 7,850 Low / 20,000 Enhanced reference limits. These are mesh counts, not FPS.
- Windows x64 client and server were cross-built and their executable architecture and archived hashes checked. The binaries are unsigned. Extract before using the provided launchers.

# Playtest 0.65 Gatewatch

- The preserved v0.63 archive was the only development baseline; the unavailable v64 source was not reconstructed. Shared-room protocol stays at v23, and character saves are unchanged.
- 555 Rust tests and 31 packaging checks passed. Existing ignored Rust tests: 1. New coverage includes committed arena arts and parries, class footwork, safe simultaneous returns, locked-target range and cover, and the unchanged renderer geometry budgets.
- Low Jade Gate uses 11,965 static triangles and Enhanced uses 15,973. These are geometry counts, not FPS measurements. The shared combat effects batch is back within its original 3,600-index limit even with waypoint markers.
- The Windows client and self-hosting server were cross-built for x64 and verified as Windows PE binaries with matching SHA-256 hashes. Native Windows execution and hardware frame rate remain unverified. These preview binaries are unsigned.
- Open Enter-Bot-Court.cmd, Explore-Jade-Gate.cmd, or Try-Moonwater-Trials.cmd to try the new work without writing a campaign save.

# Playtest 0.63 Jade Gate

- Windows x64 client, server and test executables cross-compiled. The runtime tests and an interactive Windows playthrough have not been run. No Linux build or game screenshot was produced.
- Low, Enhanced, Sky, and ground-ink shaders compiled and linked under standalone GLES 2. A sky-only render using the bundled cloud atlas changed at a later phase, wrapped back to the start, and did not move in Ember Court. This is a shader check, not gameplay or graphics performance evidence.
- On Windows, extract the ZIP and start **Explore-Jade-Gate.cmd** or **Explore-Jade-Gate-Low.cmd**. Click a point around the arch to see the destination and turn markers; right-drag rotates the camera. Use **Fight-Reed-Patrol-Low.cmd** for a no-save enemy nameplate and target-lock check.

# Playtest 0.62 Silverpass Springs

- The release Windows x64 client and server cross-compiled. Windows test binaries were compiled, not executed. Both exact outdoor shader variants compiled and linked under standalone GLES 2. The package verifies the Windows executable architecture and includes the complete source separately.
- No Linux build or Linux executable was produced for this release. Windows gameplay, same-camera screenshots, hardware FPS and memory are not verified. The compatibility-runtime launch was blocked before the game could render.
- To exercise the latest changes on Windows, start **Visit-Silverpass-Springs.cmd** for the lookout, **Try-Moonwater-Trials.cmd** for live skills/Guard behavior, and **Try-Lantern-Wolf.cmd** for the companion. Try a compact window and a maximum-size window. All three are no-save exercises.

# Playtest 0.46 Highwatch

- **Spatial framing and interface:** the Reed camera keeps the player and live threat in view without changing movement directions, snap-turning the orbit, or reusing boss framing. Live targeting and cast state drive the single enemy header. The scored contract panel uses the objective wing, not the enemy header. Layout assertions cover 320×220 through 3840×2160. Test the alternate angle with V and keep Q/F and wheel controls.
- **Environment:** the Reed weighhouse and its worn-stone loading court use the existing timber, slate and stone pipeline, with a solid foundation and navigable apron. The new art adds 1,364 Low / 1,766 Enhanced static triangles without another material, texture or render stage. Navigation tests cover each patrol route and passage to Silverpass Lookout. Matched screenshots use native software GL and the same baseline camera, spawn, 1280×800 window and Low preset.
- **Combat:** Cutter, Lancer and Sapper windups, releases and recoil follow the animated weapon and cloth/armor sockets. Interrupted or culled casts cannot keep emitting the same release. Combat ranges, authoritative timing, damage, progression, saves and protocol 22 are unchanged. Live native inputs cleared the three-enemy Sweep and advanced the ordinary Reed Bridge quest to Elder Lin with earned rewards.
- 488 Rust tests and 27 packaging checks passed, with the full-minute company commission opt-in. Windows x64 was cross-built; no native Windows playtest was run. Intel and Apple Silicon macOS were type-checked, not played. Linux software GL is not a performance result for minimum-spec hardware.

# Playtest 0.45 Ascension

- **Silverpass route:** the lookout is an atlas destination with a tested walkable route from Reed Road. The ground-level apron is playable and pillars/retaining stone align with a solid obstruction. The upper cliff galleries remain scenery. A native Linux Low walk reached the arrival radius by selecting the atlas destination and letting the normal route controls guide the player. New mesh checked against limits of 1,340 Low / 1,930 Enhanced triangles. Room-scale, video, and platform performance were not inferred from those counts.
- **Progression:** old player levels 1–10 and the fox’s first three thresholds retain their behavior. Real reward and save/restore tests exercise XP carry, level caps, higher fox skill tiers, marked-strike Qi, and capped XP/loot. A deliberately seeded no-save native Low rehearsal started at traveler 99 and fox 119, then reached 100 and 120 on an actual patrol fight. At cap, the fox Pack showed 28 Pounce damage, +16 Mark damage and +10 Qi, and up to 32 damage blocked at 75% by Ward. This verifies the top boundary, not a complete playthrough from Level 1.
- **Combat and rewards:** the exact hit shapes and timing remain authoritative. Nearby fights display one prioritized instruction rather than several overlapping ones; distant unselected names are suppressed. Verified a real five-salve stack and its silver value in the Bag from a native cap fight, as well as an accepted Ward cast. Patrol payouts are deterministic by source and player tier, and do not replace the existing inventory, sell rules, or collaboration credit.
- Profiles keep the same schema. Client and host must both be on protocol v22; older clients would display the old progression caps. Windows x64 was cross-built, not played. Apple Silicon and Intel macOS were type-checked, not launched. All native graphics evidence uses software GL on Linux, not a minimum-device GPU performance measurement.

# Playtest 0.44 Daybreak

- Matched 1280×800 native Linux Cinematic captures use the same launch camera for Jade Pass market, Moonwater Quay, and Highland Springs. New art includes the Kingfisher Post rain eave and timber gallery, a working-wharf silhouette with a hoist and fitted sail, and a fractured spring bed with cedar ledges. The images are game frames. Scenic structures are not new vendors or quests.
- Low at Moonwater renders a 384×192 cloud texture, a 512×352 static contact field, a separate water material, and a bounded colour-only present filter over the existing 75% scene resolution. A live F2 test switched Low → Enhanced → Low. Fog stayed off and the HUD stayed at native resolution. Low does not use the full sun map or screen depth resolve.
- The exact native Linux fitting-room binary equipped Red Jade through keyboard input (115→100 max HP, 264→273 power), then equipped Silk Gate Sigil (103 max HP, improved arts). The equipment comparison uses game calculations. No campaign save was created.
- On the exact native Linux Reed Patrol, Bag received a real Salve drop; U consumed the item and restored 24 missing HP. Its original slot remained selected at zero and exposed source/value information. Gear and Bag remain distinct and use existing authority.
- 464 Rust tests and 26 packaging tests passed; one full-minute company commission test is still opt-in. Windows x64 was cross-built and checked as an archive, not played. Intel and Apple Silicon macOS were type-checked, not launched. Native visuals use software GL; no low-end hardware FPS or commercial readiness claim is implied.

# Playtest 0.43 verification

- Native Linux software GL: the exact packaged Low client started a no-save patrol with a Level 1 fox. Live clicks rested and recalled it, Mend restored 18 HP after a hit, and a clicked Ember Ward blocked 5 damage. Actual raider defeats raised the fox to Level 3. A staged integrated run also confirmed that Ember Mark added 6 damage to an eligible strike.
- Gameplay regressions cover locked-target preference among eligible enemies, mark deletion when another traveler deals the final hit, and clearing in-flight pet actions when entering Silk Gate without dropping XP or recovery. New fox audio uses fresh snapshots only; asset files are bundled.
- Matched native Cinematic captures show the East Reed customs galleries, irrigation channels, updated raider silhouettes, and HUD. The galleries are scenery, not interactive stores. Geometry checks kept buildings outside the playable boundaries and shallow stone detail below warnings. An integrated Low sparring run exercised J → K for all three schools with retained combos.
- The quay camera now checks the actual building face when the orbit ray begins inside its safety margin, and selects a clearer bearing when the current one collapses. A regression test models the near-wall case. Four native route replays at standard and close zoom over the old failing Moonwater route showed no avatar clipping in 40 sampled frames.
- 455 Rust tests and 24 packaging checks passed. One known full-minute commission test remains opt-in. Windows x64 was cross-built, not playtested. Intel and Apple Silicon macOS were type-checked, not launched. The save schema and protocol v21 are unchanged. Software GL and geometry budgets are not evidence of actual low-end GPU frame rates or production MMO readiness.

# Playtest 0.42 verification

- The exact packaged native Linux Low client started with a fresh Level 1 fox. Five actual raider defeats raised it to Level 3. The HUD showed 24/54 XP after the second kill and 54 XP MAX after the fifth. An actual Ember Mark added 6 damage to a strike. The earned Shift+N Ember Ward cast and blocked 5 incoming damage. This scenario uses normal enemies and payouts but writes no campaign save.
- World tests cover credited, active-companion XP; no gain for bystanders; save round-trip and migration of older fox levels; one-use matching Ember Mark; Ward level gate, no consumption on a manual perfect parry, and its single protection. Focused renderer tests cover fox poses and the revised H actions and effects. The new Reed Road scene was inspected on native Low and Enhanced; its additions avoid gameplay blockers and warning height.
- Windows x64 was cross-built but not played here. Intel and Apple Silicon macOS were type-checked, not launched. The visual and gameplay evidence is from native Linux software GL and does not establish minimum-hardware performance.
- v0.42 raises the client/host protocol to 21. The solo save schema is unchanged, with an optional, capped fox-XP field and a backwards migration. There is no claim of a production MMO launch.

# Playtest 0.41 verification

- The exact packaged Linux Low client performed a real Fox guard (4 damage prevented) and pounce (9 damage), then clicked Auto on without Tab, earned 22 XP, clicked it off, and opened the bag containing a dropped Reed Salve. This was the normal patrol simulation with a temporary rehearsal character, not an injected inventory. It produced no campaign save.
- Tests cover enemy acquisition and collision-aware pursuit, manual priority and stopping, contributions and private loot, pouch save round-trip and bounds, salve consumption, Wen's sale restrictions, and fox pounce/guard validation, cooldown and eligibility. Current fox action timers are not saved; regular earned loot is.
- The XP strip and bag were also checked at compact sizes. All three revised school weapon/skill tracks were inspected in Linux rehearsal builds. The source includes the prior Vault and renderer work. The attached native footage is silent and uses normal playback speed.
- Windows x64 is cross-built, not playtested. Intel and Apple Silicon macOS are type-checked, not launched. Native verification used software GL on Linux, not a minimum-device frame-rate benchmark. This is a playable milestone, not a verified production MMO launch.

# Playtest 0.39 verification

- Matched native 1280×800 Cinematic captures at Jade Pass, Moonwater Quay and Highland Springs. These are normal game renders with fog off. Small idle poses, clouds and water can vary between the screenshots.
- Enhanced uses five landmarks from the displayed human rig to estimate a soft shadow without a second mesh scene. The inexpensive Low preset keeps boot contact. The renderer test covers movement interpolation, invalid joint values and rejection of stale shadows after teleportation.
- Windows x64 was cross-built, not played. Intel and Apple Silicon macOS type-checked, not run. The software-GL evidence does not represent minimum-spec hardware performance.
- This is a daylight rendering pass; character mesh and material authoring across the full game remain unfinished. The game protocol and save schema are unchanged from v0.38.

# Playtest 0.38 verification

- The packaged native Linux Low client was played from the Tender through the guided Vault route. It parried a live warning without damage, exposed the keeper, won, returned to claim and equip the Ward Pendant, and reset in Stone Staff with no campaign saves. The native video is real Low gameplay, without audio or sped-up footage.
- Simulation tests cover exact cross/sweep collision footprints, wounded cadence, parry expiry and damage for all three schools, bystander safety, a clean rehearsal knockout, and the campaign pendant's save round-trip. The new short strike buffer drops on context changes; the new warning cues are covered by event tests, not an audio listening check.
- The native Enhanced/Cinematic entrance and native Low gameplay were visually checked. The paired Native Cinematic screenshots use the same location but the revised follow camera. Geometry budgets and software-rendered capture are not hardware FPS measurements.
- Windows x64 was cross-built and the archive checked, but not run on Windows. Both Intel and Apple Silicon macOS were type-checked, not built or played as macOS apps. The new live attack raises the host/client protocol to v18; the solo save schema is unchanged.
- This milestone is a playable rework of Lantern Vault with shared movement and input changes, not a complete massively multiplayer launch.

# Playtest 0.37 verification

- 385 standard Rust tests and 20 packaging checks passed. The full-minute cooperative commission remains opt-in. Formatting is clean. Renderer tests were rerun after partitioning the warning fills to remove overlapping surfaces.
- Live Low input confirmed a timed guard, a third-hit interruption, a win, F7 rematch and Stone Staff switching with no save directory. The authoritative 35% opening, expiry, wounded attack cadence, spectator safety, shared reward credit and all three schools are also exercised in simulation tests.
- The before/after scene image uses actual native defaults, so camera framing differs between versions. The released clip is cut from real Low gameplay. Software GL testing does not establish minimum hardware requirements or real-GPU frame time.
- Windows x64 was cross-built, not playtested. Intel and Apple Silicon macOS were type-checked without native launch. The Windows package remains unsigned.
- Normal saved hunts still award the bound +8 HP Storm Pearl only to eligible hunters. The serialized opening timer is an optional live field, not part of character saves. Update both client and server when hosting.

# Playtest 0.36 verification

- 371 Rust tests and 19 packaging checks passed. House rules, combat and shared-world integration remain covered. The existing full-minute commission scenario remains opt-in. Formatting is clean.
- Native Low played through the three named captains and Warden on the integrated client. The release client resumed authentic checkpoints, verified the boss-to-shrine return, lit the lantern, and saved the Wayfarer oath. A second native process confirmed the finished profile reopened.
- Real Low and Enhanced inspections covered the Western Shrine, trade gate, and market motions. Integrated native Low Crossfire cleared four real enemies; Quiet effects was inspected on the stage build. A match of two captured game frames is not a quality score or a target-GPU benchmark.
- Windows x64 was cross-built and archive checksums were validated. Intel and Apple Silicon macOS were type-checked without a native run. The executable remains unsigned.
- An optional field records named captain credit. Older count-based hunts load with their previous rules. The room wire protocol number stays v17; update both sides if hosting. Back up saved profiles before downgrading, because older versions do not recognize the new in-progress checklist.

# Playtest 0.35 verification

- 358 standard Rust tests and 18 packaging checks passed. The full-minute co-op commission test remains opt-in. Game source formatting is clean.
- Native Linux verification covered matched Reed Road and Jade Blade inspection captures from the two actual clients. Grass and cliff geometry, materials, and the depth-contact resolve are rendered during normal play, not added to screenshots. The mask diagnostic confirmed the removal of visibly quantized planar stripes.
- Linux Low and Cinematic verified a Sweep win, switching to Crossfire and Reinforcements, and retry without saving. Low also verified the wave break through the game UI. Starter-school behavior across all three contracts is also covered with real simulation input in the library tests.
- Native Linux F2 toggles and resizing from 1280×800 to 960×600 and back stayed live. Windows x64 was cross-built. Intel and Apple Silicon macOS were type-checked. No target-GPU benchmark or Windows playtest was performed.
- The Macroquad source in the source archive differs in its depth handoff and precise scene-depth option only; its existing licenses are included. No wire or save fields were added.

# Playtest 0.34 verification

- 345 standard Rust tests and 17 packaging checks passed. Formatting is clean. The full-minute co-op commission test remains opt-in.
- The standard integration tests complete and reload the guided opening chapter. Native Linux Low clicked Lin’s Speak button, followed the route, cleared the three real raiders, and returned to Lin to unlock the Iron Warden; defeated the Warden and completed the chapter in the isolated native test save. This was a fresh test profile, not a user save.
- The native Linux Cinematic Reed Patrol rehearsal showed real enemy tells and combat. F7 reset the rehearsal without writing a save. The route card and actor tells are not scripted playback.
- Windows x64 was cross-built; both macOS architectures were type-checked. Native runtime verification was on Linux software GL. No hardware frame rate is asserted.
- Matching client and host versions are recommended. The protocol and save schema are unchanged, but legacy clients do not recognize the new Raider line warning.

# Playtest 0.33 verification

- 328 Rust and 16 package tests passed, and formatting is clean. The existing full-minute commission test remains opt-in.
- All three schools won native Linux practice rounds on Low and Enhanced. Jade and Mist used Cinematic; Stone used Enhanced without supersampling. The school chips and numeric switching create a fresh local round. F7 retains the selected school, resets the result, and writes no save.
- The timer advances from the live simulation’s first enemy warning or contact and freezes at the first win or loss. Normal Moonwater, multiplayer, story progression and save/wire schema are unchanged.
- Native matched presets and route checks cover the revised riverbanks and Highlands water. Distant terrain is still part of the prototype. No FPS promise follows from tests run on a Linux software renderer.
- Windows x64 was cross-built and the package manifest verified. Intel and Apple Silicon macOS were type-checked. Neither Windows nor macOS was playtested here.

# Playtest 0.32 verification

- Moonwater Sparring is a fresh, local no-save rehearsal. The local rehearsal explicitly permits attacks and incoming damage inside the quay. Shared worlds and ordinary solo Moonwater visits retain their existing sanctuary rules.
- Sparring uses the real movement, damage, combo, art and guard simulation. The cards show the latest observed action and the foe's actual health. The camera frames player and rival from the side, with room for the warning boundary.
- No wire or save schema change. The new costume and action work is scoped to Jade Blade. Low preserves the stage and action rig with its lower graphics budget.
- 316 standard Rust tests and 16 packaging checks passed. Formatting is clean. The existing full-minute company commission test remains opt-in.
- Both the native Linux Low and Enhanced Cinematic clients finished the local round and reset it with F7 without changing a campaign save. Live keys were used to exercise the three-hit combo, Crescent Cut, Reed Flash, Guard and Parry on the staged Linux native build.
- Jade's skinned outfit and body together use about 7,290 Low and 19,097 Enhanced triangles before equipment and effects. Moonwater's regional geometry uses 9,402 and 18,692 triangles respectively. These local geometry counts are not FPS measurements.
- Windows x64 was cross-built but not played here. Intel and Apple Silicon macOS were type-checked. No minimum-hardware frame rate was tested or promised.

# Playtest 0.31 verification

- The server, world rules, wire format, save schema, and Windglass quest data are unchanged. Footwork, aim display, the partial action clock, and step audio are local presentation changes.
- Each rendering preset uses the same feet and hand rig. Enhanced draws at most two soft sole-contact patches per character, fading as each foot lifts. Low retains its existing actor shadow and does not submit the extra patches.
- Action interpolation is bounded to one known 50 ms tick. Packet stalls do not repeat or invent attacks. The display turn takes the short route; weapon aim resolves to the authoritative direction during attacks, guards and dashes.
- 309 standard Rust tests and 15 packaging checks passed. Formatting is clean. The full-minute company commission test is still opt-in.
- Native Linux Low completed the Stone Staff duel and reset it with F7, with no campaign save. Live Enhanced footage uses Jade Blade. All three weapon styles were exercised on Linux.
- Native Linux sound playback through a virtual ALSA device contained the actual game footstep samples during a no-save walk. The comparison clip is silent.
- Windows x64 was cross-built but not played here. Intel and Apple Silicon macOS builds were type-checked, not played. No target-device frame rate is asserted.
- The release comparison uses native Windglass footage from the released 0.30 and the 0.31 files with the same input script and camera flags. It is a motion comparison, not a frame-rate benchmark.

# Playtest 0.30 verification

- 297 standard Rust tests, 15 packaging tests and the formatting check passed. The existing full-minute commission test remains opt-in.
- Native quality comparisons use the same Observatory arrival perspective at 1280 × 800, fog off. The direct duel uses its own closer camera; no concept images are used as evidence.
- The focused projection stores depth in BA, keeps the wide RG projection, and shares the existing 2048² color target. The standalone toggle isolates the two projections for testing; Low compiles the focused path out. AA and optional higher-resolution rendering affect the scene, not HUD text.
- Windglass is a playable encounter with the existing reward and weather patterns. The stone arcades are authoritative blockers, the playable court stays below warning marks, and the recorded cast direction matches the simulation.
- The direct duel runs in a separate no-save local world. It awakens the same Sentinel as the regular quest. F7 restarts only a rehearsal. Native Stone Staff defeated the Sentinel and retried with no save. It does not award durable Resonance.

- Native Low input reached Suyin, accepted the hunt, defeated the Sentinel, activated the beacon and returned to claim Windglass Resonance and the displayed 85 silver total. The direct rehearsal and the normal chapter use the same damage and quest counters.
- Windows x64 was cross-built. Intel and Apple Silicon macOS were type-checked. The native scene and route were played only on Linux here; no performance claim for a user GPU follows.
- Windglass art uses 4,494 Low and 8,007 Enhanced static triangles in the selected monument geometry. The separate guardian comprises 20 joints and 2,804 Low or 4,168 Enhanced triangles. These are local geometry counts, not whole-scene benchmarks or timing.

# Playtest 0.29 verification

- Matched scene reviews use the normal native 1280 × 800 front view, fog off, before and after screenshots with the original displayed RGB. The PNG export no longer asks viewers to composite the already rendered desktop frame again.
- The material and silhouette changes belong to the actual meshes and lit surfaces. Ground collision, net protocol 17, quests, parry windows, damage rings, rewards and the no-save areas have not changed.
- The panoramic sky texture is retained while Enhanced draws with it. Low still skips the texture and secondary material weathering. The central terrain and local routes remain unchanged; new scanned outcrops sit beyond the simulation. 
- The selected Jade Pass architectural scope measures 11,579 Low / 15,909 Enhanced triangles, including the gate. The Iron Warden scope measures 3,670 Low / 6,534 Enhanced. These are local mesh counts, not target-device frame time.

- Linux native Enhanced and Low captures verified the market, hero face and Warden. A native Low market rehearsal accepted Mei's parcel, used the journal route to the inn, and collected the actual 8-silver reward without creating a save. The sky crop was inspected against the previous release after retaining the photograph's texture handle.
- Windows x64 was cross-built, and Intel/Apple Silicon macOS targets were checked. Runtime verification here was on Linux only. No minimum-device frame rate is asserted.

# Playtest 0.28 verification

- 286 standard Rust tests passed; one unchanged full-minute company cooldown test remains opt-in. All 14 packaging checks and the Rust formatting check passed.
- The direct duel uses the same authoritative Iron Warden as the campaign. The local no-save launch and retry do not create or update a solo profile. The gear workshop remains a separate launch with its loadout step.
- Danger shapes, reach, telegraph expiration, damage and rewards remain simulation data. The HUD reads the authoritative ring and reports whether the player is inside. Ground presentation covers both warning types. Reduced motion leaves the hit boundary visible.

- Native Linux input reached a real Gold result in the direct Stone Staff duel and confirmed F7 returned to a fresh 270-HP Warden without a save. Native Enhanced and 640 × 360 Low/reduced-motion captures use distance fog off. Windows x64 was cross-built and packaged; Apple Silicon and Intel macOS targets were type-checked. Neither platform was played here.
- Static court geometry measures 4,092 triangles in 8 batches on Low and 6,600 in 10 on Enhanced, compared with 4,777 and 7,199 triangles in v0.27. The central floor stays below the warning plane. These are small local mesh counts, not frame-time claims.

# Playtest 0.27 verification

- 278 standard Rust tests and 13 packaging checks passed. The unchanged full-minute company cooldown test remains opt-in.
- Compared the native waterfront from the same v0.26 and v0.27 preview position, at 1280 × 800 with distance fog off. Character comparisons use the actual native models, not concept art. The scope is one district, school identity, the inspection UI, and battle visuals; there is no protocol or save-format change.
- The integrated native Linux Low rehearsal used the normal Atlas route and three E interactions: speak with Lian, read the ledger, then return for 24 silver. No gameplay save was created. Existing private play, inventory and rewards use protocol 17 as before.
- Moonwater dressing uses 8,710 Low and 17,712 Enhanced triangles compared with 11,668 and 21,072 in 0.26. These counts are specific to district dressing and exclude approach lamps, actors and terrain. They are not frame-time measurements.
- The character rig retains shared joint/sockets and motions. School identity changes its rest geometry, eyes/hair and outfit details. Low keeps the school silhouettes and skips the enhanced water detail; no target hardware frame rate is asserted.
- The 640 × 360 native window verified Face/Outfit, orbit, keyboard and button exits, and locally persisted reduced-motion combat settings. A 7-second native Workshop run verified the warning ring remains visible under the effect. It preserves the main path shape and authoritative telegraphs; interpolation, glints and debris are presentation only.

- Windows x64 was cross-built, and Intel and Apple Silicon macOS were type-checked. Neither was playtested here. Native game verification was on Linux.

# Playtest 0.26 verification

- 269 standard Rust tests and 12 packaging checks passed. The separate full-minute company cooldown test remains opt-in.
- This is a scoped visual rebuild, not a new systems milestone. Same-view native Linux comparisons use the original effective lens at 1280 × 800 with fog off. The new stepped architecture and stone apron, physical ridge shapes, timber/plaster/masonry materials, and school costumes are in the Rust renderer, not post-edited screenshots. Normal play uses corrected radian perspective, with a separate matched lens for visual review.
- Enhanced uses a 2048² sun map, weighted shadow edges, a baked local contact field, soft moving actor shadows, and different roughness for tile, wood, cloth and brass. An optional screen-space pass smooths high-contrast scene edges before drawing the HUD. A tighter depth range addresses visible striping on the layered paving and panels. Low excludes the heavy shadow/contact field and post-resolve; both tiers were inspected in native runs.
- The character rig is retained, with improved foot placement, costume silhouettes, fitted protective pieces, and exact native portraits for the three schools. The existing faces are not a separate new face library. Compact native UI, larger layouts, and invited social flows were checked. Low is a rendering choice, not a minimum-hardware claim.
- Windows x64 was cross-built and packaged. Apple Silicon and Intel macOS were checked. Neither platform was played here; native proof is Linux. Co-op still uses protocol 17 and the same saved-world systems.

# Playtest 0.25 verification

- 258 standard Rust tests and 12 packaging checks passed. Windows x64 was cross-built; Intel and Apple Silicon macOS were type-checked. Native runtime was verified on Linux only.
- Two independent native clients created and joined a company, gathered the actual resources, made their kits, delivered both to Wen, and reopened the game over an authenticated private connection. The board gained its real public banner. The scene and the compact 640 × 360 UI showed the active term. A native purchase charged 7 instead of the ordinary 8 silver.
- A separate three-client server suite verified private invites and receipts, two eligible contributors, outsider discounts, leadership succession and revocation once the company falls below two members. Forced restart kept the exact original term deadline. The dedicated full commission cooldown test also waited a real minute and passed separately. These tests use disposable profiles and rooms.
- The public board now has correct E reading priority over the overlapping Elder prompt, and quotes the same price that the merchant uses. An offline preview does not manufacture a company or term. The foot placement improvement was tested on both graphics tiers. This is not territory ownership or a public game service.

# Playtest 0.24 verification

- Actual native Linux clients gathered ordinary materials, walked to Jade Pass, reviewed an offer, declined or canceled without exchanging anything, and deliberately accepted a new offer. The compact 640 × 360 view kept both terms and stock changes readable. Confirmation requires two separate actions. The exchange animation is driven by the actual settlement, not an offer preview.
- Three authenticated peers on a private loopback host tested visibility, old requests, eligibility, deadlines and persistence. A neutral traveler saw no terms or inventory. Forced restart after the server acknowledgment preserved both inverse receipts, both balances and unchanged silver. Tests cover a failed save, a single-sided receipt and both stock limits.
- The new pavilion has a real navigation and camera footprint. Its balance illustrates only the current player's offer. Original hero attention and a short receipt gesture are rendered at both graphics settings. This is direct private item barter only, not a global economy, auction house, guild membership or public networking.
- Both client and host use protocol 16; backup older saved worlds before upgrading. Native hardware qualification and public hosting are still out of scope.

# Playtest 0.23 verification

- 220 integrated Rust tests and ten packaging checks passed. The desktop build was cross-compiled for Windows x64 and type-checked for Intel and Apple Silicon Macs; neither was played here.
- Reedbank Works connects to the normal west-bank path. Native Linux clients opened it from the atlas and keyboard shortcut, gathered at real world positions, watched a depleted reed patch sprout and reopen, crafted a Linen Compress and a Kiln Lantern Kit, sold the kit to Wen, and reopened their saved workshop receipts. The compact 640 × 360 interface was exercised as well as 1280 × 720 and Enhanced rendering.
- Two real invited players contested one resource: exactly one received the material and private receipt, and both saw the same regrowth time. Authenticated socket tests forced host exits after crafting and after selling, resumed the same inventories and cooldowns, and rejected stale requests without paying twice. Solo and guest behavior remain distinct from host-owned persistence.
- Potter Yue follows one authored 70-second schedule between wheel and kiln. Crafting stays available during the shift. Low uses reduced mesh detail; no minimum GPU or WAN scale is claimed. A closer Wen approach now leaves room for the camera rather than routing the player onto the merchant. Matching Windows/macOS clients require protocol 15.

# Playtest 0.22 verification

- 195 Rust tests and nine packaging checks passed. Two authenticated native Linux clients invited, declined, accepted, readied, held separate seals, survived both Custodian warnings, parried, won and returned individually. Low at 640 × 360 and Enhanced at 1280 × 720 were exercised. Both clients also cleared at full health in the final art pass.
- A real two-client host suite killed and restarted the authority after granting the Sigil, XP and silver to both contributors. Both profiles restored; repeating the clear could not duplicate payment. Separate tests cover guest exclusion, private invitations, expiry, departure, consent reset and independent instances. Inside the instance, positions use four animated approach/stance anchors rather than free-roaming movement.
- Silk Gate's static mesh is 5,250 triangles on Low and 6,538 in Enhanced. The Custodian adds 3,056 or 5,496, respectively. This is geometry evidence, not target-device frame timing. The player HUD shows the focused target, shared wave and parry window; the distinction is not conveyed by color alone.
- Original cues played through a real native Linux PulseAudio test sink; an output capture confirmed nonzero audio before F12 and silence after, matching the saved preference. The native Linux client also accepted an ordinary close-window event and exited cleanly.
- Windows x64 was cross-built and packaged. Apple Silicon and Intel macOS were type-checked. Neither platform was played or listened to here. This is trusted private hosting, not public matchmaking, production encryption, GPU qualification or a completed MMORPG.

# Playtest 0.21 verification

- 163 Rust tests and eight packaging tests passed. Storm Antler's field patrol, voluntary participation, charge and ring dodges, third-strike interrupts, shared credit, reset and respawn were exercised. All three schools can clear the encounter. The Storm Pearl adds 8 maximum HP once, not every time the boss is killed.
- Native Linux verified F5 from the normal Reed Road chapter, walking into joining range without picking a fight, live warnings/interrupts, and a Low-mode hunt victory with the +8 HP reward and respawn clock. High and Low renders include the new animated elk and Highland Springs environment.
- An invited local host test used two real clients, disconnected and restarted the host, restored a credited parcel reward, and confirmed no repeat payment. Duplicate active slots and uninvited guests were declined in saved mode. Completed market outcomes survive until their original expiry; unfinished cargo, player positions, fights and chat do not. Tests cover invalid data and the exclusive host lock.
- The native client opened a local test invitation through F6 and showed its host-save status. Windows x64 was cross-built; Intel and Apple Silicon macOS were type-checked. Windows and macOS were not played here. Update private clients and host to protocol v13. The invitation handshake is not transport encryption; no public access or production-scale network claim is made.

# Playtest 0.20 verification

- 141 Rust tests and seven packaging checks passed. Reed Crossing's simulation tests cover real movement over the bridge, same-tick supply handoffs, capacity and departure handling, the 45-second deadline, both outcome timers, actual 5/8/11-silver purchases, expiry, and both skiff directions.
- Two real socket peers joined a private loopback server, collected bundles concurrently, and saw the same shared 3/3 outcome. This is an in-memory world state shared by connected players, not a permanent territory record.
- Native Linux tests at 1280 × 720 and 640 × 360 exercised pickup, Atlas and F4 routes, three actual handoffs, the Restocked state, boarding the ferry and the opposite landing. The field role shows actual prices and closes stale map routes.
- The changed props consist of a skiff and landings, depot stock, carried sacks, and a ferry crew shift. The bridge stays usable on both outcomes. This is a shared field event, not a solo challenge medal, roam-boss encounter, or a full NPC schedule engine.
- Windows x64 cross-built and zipped; Intel and Apple Silicon macOS type-checked. Windows and macOS were not played here. Use protocol v12 on both client and server. No new solo save migration required. Public servers, persistent guild territories, WAN load and a real minimum GPU are not established.

# Playtest 0.19 verification

- 129 Rust and 6 package tests passed. All three schools win the Warden practice through normal combat inputs using a second art and different gear. Tests cover locked items, save round trips, weapon tradeoffs, shared-world exclusions for solo medals, aid cooldowns, and compatibility with older solo profiles.
- Native Linux verified the three secondary skill types, gear preview and equip, saved equipment after restart, real Warden damage, and a Lantern Fox heal followed by its cooldown. The Warden and player have new articulated poses; robe and off-hand intersections can still occur.
- Ember Court has new quarry architecture, four physical brazier plinths, a shared collision route, and a separate workshop-only dusk lighting pass. Both Enhanced and Low were captured. It is a solo rehearsal, not an open-world event, raid, or public matchmaking system.
- Timed solo Warden grades use Gold at 8 seconds or less, Silver at 18 seconds or less, and Bronze otherwise for an eligible clear. The countdown is not a previously earned medal; casual shared play never produces a solo result. The power display is a loadout estimate, not a rank.
- Two real private loopback peers exchanged messages. Tests cover sender attribution, soft private errors, rate and Unicode length limits, and late joins. Chat is session-only, unencrypted and unauthenticated; shared characters do not persist.
- Windows x64 was cross-compiled, not launched on Windows. Apple Silicon and Intel macOS were checked, not run. Match v11 client and server. No claim about minimum hardware, WAN scale, or competitive PvP readiness.

# Playtest 0.18 verification

- 87 Rust and 5 packaging tests pass. Both courier outcomes are exercised through normal movement and TALK in the authoritative simulation, including restoring a parcel in transit, restoring the chosen outcome, and not earning the other payout afterward. Approach points stop within talk range without routing onto the NPC.
- Linux native input runs exercised Mei's dialogue, both Atlas routes and separate one-time payments (Ren: 8 silver and up to two tonics; Wen: 18 silver). The Wen test confirmed that advice and farewell do not buy a tonic. The separate purchase action still costs 8 silver. Compact dialogue was checked at 640 × 360.
- Kingfisher Post has a working pigeon loft, parcel pickup and different delivered linen props at each recipient. A local porter walks and pauses on a tested clear route. The town art uses three distinct NPC base meshes across seven roles, with gestures and different clothing. Both native quality tiers were rendered. This is presentation-only street movement, not persistent world NPC schedules.
- Windows x64 was cross-compiled but not played on Windows. Intel and Apple Silicon macOS were checked, not run. Protocol v9 requires matching client and server. Old solo profiles load with the new job unstarted. No durable shared identities or real hardware performance floor are established.

# Playtest 0.17 verification

- 75 Rust tests and 5 packaging tests passed. Jade Pass mesh tests keep the quest and trade paths open, connect the camera bounds to real roof heights, and count 9,107 Low versus 14,798 Enhanced triangles for the selected buildings and gate. These counts exclude terrain, trees and actors.
- Native Linux at 1280 × 720 verified the revised HUD, nearby interaction, Elder Lin writing `Hunt(0)` to an isolated save, atlas objective and walking, and the quest journal. The 420 × 300 window was also captured on Low. Comparison images are direct game captures with the market camera and distance fog off.
- The new 66-joint courier uses a shared skin and layered clothing, with 19,754 Enhanced or 7,857 Low core triangles before school accessories. The new villager is a separate static body, not a replacement for all NPC and enemy animations. Source recipes and credits are bundled.
- Low draws the 3D scene at 960 × 540 in a 1280 × 720 window while the interface stays full-size. This is a pixel-work reduction, not a minimum-system requirement. Static scenery outside the camera frustum is skipped. The sun-map depth correction and terrain projection were inspected in actual Enhanced renders.
- In three alternating Low runs per version, standing in the market with the same 1280 × 720 window and fog off, the median run p95 fell from 100.06 ms to 81.83 ms. The median run p50 fell from 80.01 ms to 59.71 ms. Raw reports: `frames-v17-market.json`. This is a Mesa software OpenGL comparison that includes the new Low scene resolution, not hardware, movement, or equal-internal-resolution shader performance.
- Windows x64 was cross-compiled and packaged, not played on Windows. Apple Silicon and Intel macOS were type-checked, not run. Wire protocol v8 and solo save compatibility are unchanged. Private shared accounts and reconnect remain unimplemented.

# Playtest 0.16 verification

- 63 Rust tests and 3 packaging tests passed. A normal test character with a completed Windglass save routed to the Tender, raised the ward, fought the Vaultkeeper, claimed and equipped the pendant, and reloaded it from persisted progress. A separate authoritative two-player simulation proves both eligible contributors receive credit for the same kill. Existing local TCP tests are not a real WAN Vault run.
- Native Linux keyboard playback confirmed the tender, atlas path to the bronze lever, and Trial activation in Low. A separate isolated native completed-save fixture verified the actual Pack equip/unequip action and persisted toggle. Native Enhanced gameplay captured the cross telegraph and supported ruin geometry.
- The Vault uses one shared environment rather than private instances, matchmaking or raids. Art tags and protocol 8 clients must match the private server; old solo records default to Vault unstarted. Windows x64 was cross-compiled, not run. Apple Silicon and Intel macOS were type-checked.

# Playtest 0.15 verification

- 57 Rust tests and 3 package tests passed. The full first-adventure test earns the Seal, unlocks both branches at Elder Lin, verifies Flow's real qi cost, and reloads it from persisted progress. World tests separately exercise each school’s actual Precision and Flow changes, reject ineligible selections, and load older saves with no mastery.
- Native Linux at 1280 × 800 used 1 and 2 to train and switch mastery in a no-save rehearsal, reopening the menu to check both equipped states. At 420 × 300, choosing mastery with a new ineligible hero did not train. This does not claim native Windows validation.
- A deterministic locomotion test checks equal travel produces equal stride phase independent of frame rate, idle blends out, and a teleport does not spin the animation. Existing rig poses are not replaced. Matched native game captures shows the revised Moonwater guild geometry. City collision is unchanged.
- Windows x64 was cross-compiled and packaged; macOS targets were type-checked. Shared play now uses protocol v7. Older solo saves load with no selected mastery.

# Playtest 0.14 verification

- 49 Rust tests and 3 package tests passed. This is a presentation pass: the existing city footprints, quests, wire protocol v6 and solo save schema are unchanged.
- Captured the exact same Moonwater waterfront viewpoint in v0.13 and v0.14 at 1280 × 800 with distance fog off. Verified the changed roof, water and curb treatment in the native Enhanced renderer and ran Moonwater in Low. The comparison is gameplay, not concept art.
- Added photo-sourced wall normal/diffuse maps and isolated material tags for plaster, masonry and existing human skin. Actual walls and roof profiles are still authored meshes; base faces, bodies and animated rigs are unchanged. The art is not a photorealistic remake.
- Windows x64 builds were cross-compiled and packaged, not launched on Windows. Intel and Apple Silicon macOS were type-checked, not run.

# Playtest 0.13 verification

- 49 Rust tests and 3 packaging tests passed. The integration test walked a normal character from the shrine to Moonwater, delivered the ledger, confirmed the 24-silver reward could not be repeated, and reloaded the completed errand from a saved record.
- Real Linux keyboard smoke used the atlas to walk from Moonwater's entry to Lian, inspected the waterfront ledger after a second routed walk, went back, and confirmed the 24-silver reward on the HUD. Compact and desktop atlas/HUD paths are covered. The geometry test verifies live building meshes respect the city street and Low uses less mesh geometry.
- Native captures show the connected city exterior, shoreline material, and portrait camera. Jade, Mist and Stone use new detail meshes over the existing animated humans; this is not a replacement of faces, full anatomy, or skeletal animation. There are no playable building interiors in this slice.
- Windows x64 was cross-compiled, not played on Windows. Intel and Apple Silicon macOS were type-checked. Shared play now requires protocol 6. Previous solo saves keep progress and load with the harbor errand unstarted.

# Playtest 0.12 verification

- 45 Rust tests and 3 packaging tests passed. New tests cover native HUD layout from 320×220 through 4K and indexed Jade costume geometry in both presets. The Windglass and first-chapter regression walks still pass.
- Native Linux renderer captured the new title and gameplay at 1280×800 and the compact gameplay HUD at 420×300. On an isolated native config, keyboard navigation revealed the Shared world address, persisted a display setting, then hid the address in Solo; starting as Mist Fan created an actual Mist Fan save. Native pointer smoke verified the Guard button applies its qi cost and the quest and minimap open their real journal and atlas. The lighter gameplay HUD leaves the scene center clear; nameplates scale with the window and the self label is no longer shown.
- Enhanced uses the original assets' surface-normal textures for clay rooftops and stone paving, a warmer west-facing sun, and feathered contact shadows. Low skips the relief samples and uses a single contact layer. Jade Blade has new animated costume geometry and a closer camera, not a replaced base body or face.
- Windows x64 was cross-compiled, not launched on Windows. Intel and Apple Silicon macOS were type-checked, not linked or launched. Wire protocol remains v5 and existing solo saves still work.

- One 1280 × 800 software OpenGL Windglass run measured p95 frame intervals of 97.0 ms Enhanced and 78.5 ms Low, with 96 intervals per mode. This short run does not establish a speed gain over v0.11 (different camera and HUD) or forecast Windows GPU performance. Raw reports are included.

# Playtest 0.11 verification

- 43 Rust tests and 3 packaging tests passed. A public-API integration test walked from the western shrine to Windglass, activated the Sentinel, fought through a wind lane, lit the beacon, claimed the reward, and reloaded it. It also checked that repeated dialogue cannot farm the reward. A shared-world test confirms the dormant Sentinel does not add another active foe at login.
- Native Linux at 1280 × 800 verified Windglass in Enhanced and Low, with fog off, and captured the active cyan attack after real E and movement input. Native keyboard checks also verified the Windglass journal and atlas stages.
- New full-tree branch geometry and photo-textured needles/bark replace the old foliage cards. The Raider and Sentinel costumes are real additional meshes attached to the previous animated body rigs, not wholly new humanoid rigs. The Observatory Low mesh uses fewer than 80% of its Enhanced triangles; that is not an FPS claim.
- Windows x64 was cross-compiled, not run on Windows. Intel and Apple Silicon macOS were type-checked. Use protocol v5 binaries for shared sessions; previous solo saves default to no Windglass progress and remain loadable.

- One 1280 × 800 software OpenGL run at Windglass measured p95 frame intervals of 72.8 ms Enhanced and 39.2 ms Low (96 intervals per preset). This measures the Linux software renderer, not Windows laptop or GPU performance. Raw reports are included.

# Playtest 0.10 verification

- 37 Rust tests and 3 packaging tests passed. A new integration test starts the guided chapter, accepts the quest through the same input as the game, walks the market and bridge, fights three raiders and the two-phase Warden without editing HP or quest state, returns to Elder Lin, equips Wayfarer, and reloads the earned oath from serialized progress. The older schema-1 save fixture still loads and can earn or choose its oath. All three classes can win the authored Warden practice test.
- Native Linux keyboard checks opened a blank-save title, selected Begin chapter with Enter, used E to accept the hunt and observed Hunt(0) written to disk, then used G and observed Guarding in a real `--adventure` session. The full chapter check is authoritative simulation automation, not a full human playtest.
- The new Windows ZIP has extracted-folder Guided-Adventure, Safe-Window, and Check-Windows-Package launchers. Their commands, paths, CRCs, and SHA-256 were checked on the build host. Windows binaries were cross-compiled, not launched on Windows. Both macOS architectures were type-checked.
- Shared play requires matching v0.10 client/server (protocol 4). Older solo progress is still supported. The build supplies a complete starter chapter, not an open public MMO or the complete master brief.

# Playtest 0.9 verification

- 30 automated tests passed. New evidence: a player completes an actual simulated route through the gate and across the river; attacks work through the arch and are blocked by walls; enemy movement slides at cover; a disconnected client closes its pending socket; and a second process cannot overwrite a solo slot that is in use.
- The live atlas uses the existing quest, hero and enemy state. It adds map reading and landmarks, not teleportation or invented multiplayer systems. The atlas can start a real routed walk to a landmark. Native Linux keyboard smoke opened the atlas, selected Jade Pass, activated Walk with Enter, and reached the Jade Pass HUD zone from Western Shrine. Captured native Linux at 1280 × 800. Windows x64 was cross-compiled, not run. Intel and Apple Silicon macOS were type-checked.
- Save format and protocol v3 are unchanged. Use matching server and client to align full-resolution analog directions and cover. The established TCP cancellation regression runs on real loopback. DNS resolution already in progress is not claimed to be interruptible.
- This verifies the first foundation pass, not the full master directive or commercial MMO readiness. See DEVELOPMENT.md for the missing systems and their dependencies.

# Playtest 0.8 verification

- 19 Rust tests passed. Movement coverage checks all four counter footprints, the preview and NPC approach points, and the entire central road through the gate and over the bridge. The server and client share the updated world collision. Save format and wire protocol are unchanged.
- Native Linux client ran in Enhanced and Low, fog off. The scene now has distinct tea, ceramics, dye and produce stalls, lit paper lanterns, a wagon, staged vendors and worn street edges. The local market preview does not change existing saves.
- At the gate's lower camera, a short software OpenGL run measured 63.4 ms median / 94.3 ms p95 for Enhanced and 44.8 ms median / 57.2 ms p95 for Low. 96 measured intervals at 1280 × 800 per mode. Not comparable against older reports with a different angle; not a physical GPU or laptop claim. The raw reports are included.
- Windows x64 was cross-compiled, not run. Intel and Apple Silicon macOS were type-checked, not linked or launched.

# Playtest 0.7 verification

- 19 Rust tests passed, including animation-loop wrapping, clip boundaries, camera occlusion, save behavior and the live shared world. Animation and equipment presentation do not change balance, collision, persistence, or network behavior.
- Captured Jade Blade, Mist Fan, and Stone Staff in the real Linux client using the same camera at Jade Pass; also captured Stone Staff in Low. The footage was not recorded on Windows. Windows x64 was cross-compiled and Intel and Apple Silicon macOS were type-checked, not linked or launched.
- Enhanced blends sampled walk, strike, and hurt frames with reusable mesh buffers. Low intentionally skips interpolation. The new poses are bounded tests, not a claim of motion capture or of native GPU performance.

# Playtest 0.6 verification

- 18 Rust tests passed, including new tests for decorative terrain bounds and camera obstruction. Simulation, save format and multiplayer protocol are unchanged.
- Captured the native Linux client at 1280 × 800 in both Enhanced and Low graphics, with distance fog off and the vista camera. Also compared the old and new Enhanced scenery at the original camera framing.
- Windows x64 client and server were cross-compiled and verified as x64 PE files. The Windows build was not launched on Windows. Intel and Apple Silicon macOS were type-checked, not linked or launched.
- The new skyline, roof profiles, window lattice and fabric rendering are still a visual slice of one area. No minimum hardware or parity with a shipped MMO is claimed.

- At 1280 × 800 on software OpenGL, the original Jade Pass camera measured 50.5 ms median and 69.1 ms p95 in Enhanced; 39.8 ms median and 56.4 ms p95 in Low. One short run per mode; Low had a larger p99 spike. This is not an FPS prediction for your laptop. Raw reports are included.

# Playtest 0.5 verification

- 16 Rust tests passed. Linux x64 client and server built in release mode; the native Linux client rendered Jade Pass on both quality presets. Windows x64 executables were cross-compiled, not run on Windows. Intel and Apple Silicon macOS were type-checked, not linked or launched.
- Visual comparison: the same fixed Jade Pass camera was captured in Enhanced and Low at 1280 × 800, with distance fog off. Enhanced adds a cached shadow map and photographic sky; Low bypasses those passes. The shadow mask was inspected separately to verify that shaded pixels were calculated by the renderer. This is a visual slice, not validation of minimum hardware, production art quality, or performance on the target laptop.

- In a single run on Linux software OpenGL, Low reduced p95 frame interval from 67.0 ms to 47.6 ms at 1280 × 800 (96 frame intervals after 24 warm-up frames per preset). This includes drawing, swap and scheduling. It is not a physical GPU or Windows benchmark. Raw reports are included with the source.

# Playtest 0.4 verification

- **16 Rust tests passed**: movement and gate collision, authority and protocol, live TCP snapshots, quest steps, all three school duel simulations, attack wind-up and dodge outcomes, the seal reward, solo state restoration, native profile file handling and responsive layout.
- The Iron Warden's sweep has 0.90 s wind-up; the phase-two quake has 1.30 s. Tests verified the boss deals no damage before the countdown, and a player who leaves the ring avoids the impact. Scripted school victories are balance checks, not human playtest results.
- Native Linux rendered the actual Warden fight and HUD. A native keyboard smoke run accepted Elder Lin’s hunt, saved it to disk, ended the process, restarted the game and displayed the restored quest in the journal. Windows x64 binaries were cross-compiled, not run on Windows. Intel and Apple Silicon macOS were type-checked, not linked or natively played here.
- **16 loopback clients:** v0.3 measured 26.26 ms p95 and v0.4 measured 25.79 ms p95 for an input request through the next server snapshot, 1,600 measured samples per build after warmup. This is approximately the same in one run. The workload is movement in town and timing includes the server's 25 ms request pacing. It excludes drawing, live WAN latency and crowded boss fights. It is not a claim of supported public capacity or faster networking than other games.
- The two benchmark JSON files and `tools/bench_loopback.py` are included with source. Use the exact matching server/protocol and repeat on a quiet host.
