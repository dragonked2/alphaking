# Lantern Vale V77: The Heron

**See the new Archer up close:** Extract the Windows x64 ZIP and run `Meet-The-Archer.cmd`. It opens a no-save wardrobe that renders the actual playable model. Use right-drag or the arrow keys to orbit, scroll to zoom, and Home to reset. Press 1, 2, or 3 to compare schools. Outfit and face buttons change the lens; the six real wardrobe choices change cosmetic equipment only. The wardrobe preview does not change your campaign.

This is a model and lighting pass, not a complete visual-engine or world remaster:

- **Archer:** reshaped cheeks, jaw, nose, lips, and eyelids, with corresponding pupil placement and blink motion; modeled a layered, shoulder-length bob instead of the old knot and straw hat. The original CC0 MakeHuman-derived complexion is still the base texture; the game does not contain the supplied reference photo.
- **Outfit:** removed the oversized cape, duplicate hanging sash and old long tresses; narrowed cuffs and skirt flare and replaced the cape with an asymmetric quilted guard. The same model plays in the world, uses the same rig, and retains its bow, quiver, and authoritative combat rules.
- **Presentation:** the real-time studio has a longer portrait lens, fixed broad lighting, a clear backdrop, and direct access to every existing cosmetic style. Skin in the normal world now uses fine pore relief and softer light rolloff; the studio isn't a baked character image.
- **Moonwater:** the cargo boat has a curved stitched sail and the smaller moored boat carries its sail furled on the yard. The hulls, docks and routes are unchanged.
- **Normal campaign:** use `Start-Lantern-Vale-v77.cmd` or `Play-Smooth-Lantern-Vale.cmd`. V76’s adaptive renderer, existing saves, and protocol 27 are unchanged.

# Lantern Vale V76: Open Roads

**Start here if V75 felt laggy:** Extract the Windows ZIP, then run `Play-Smooth-Lantern-Vale.cmd`. Enhanced now adjusts the 3D render resolution under sustained load while the HUD stays sharp. If you still notice hitching, use `Play-Lantern-Vale-Low.cmd`. F3 shows FPS and the effective 3D scale. F2 still switches presets; Cinematic remains fixed for screenshots.

- Western Shrine has a clear right-hand sightline, one landmark plum, and less foliage on roads and bridge approaches. Distant treelines remain.
- The Warrior has a new facial contour, low field cap, and softer shoulder silhouette with a layered scale coat instead of the old high bun, shoulder fins, and crossed straps.
- Starts after braking carry the prior foot pose into the new gait. The Lantern Wolf has a revised chest, haunches, and muzzle, plus directional idle glances instead of constant head movement.
- Manual attacks pressed up to three simulation ticks early can execute when ready without redirecting to a different target. Movement remains live. Guard, Dash, and the Stone Ward never wait in this buffer. This applies to campaign and regular shared-world combat, not the separate Bot Court resolver.
- Regular solo progress saves off the render thread and finishes queued writes before a normal exit. The save format and network protocol are unchanged. Existing slots are kept.
- `Measure-Graphics-Adaptive.cmd` and `Measure-Graphics-Fixed.cmd` each record a comparable, local, no-save frame-time sample in Jade.

# Lantern Vale V75: Stone and Daylight

A graphics-focused Windows playtest based on V74. Start with `Walk-Bell-Court-Cinematic.cmd` to see the new granite paving and bronze seal without touching your save. `Walk-Bell-Court-Low.cmd` opens the same playable scene on the lower preset. For normal saved play, use `Start-Lantern-Vale-v75.cmd`.

- Daylight, bounce and sky are rebalanced in all outdoor zones. Stone and cloth keep separate material responses, and bright highlights roll off without clipping individual colour channels.
- The Western Shrine's forecourt has staggered beveled granite, stone drainage channels, grates, and a flush bronze inlay. The layout and collision are unchanged.
- Warrior armor now shades as iron instead of leather; tailored cloth catches directional satin highlights, and the wolf’s coat scatters light softly instead of shining like plastic. Skill icons sit in high-contrast, cut-corner insets. The regular outdoor follow camera sits lower, outside scenes with their own framing.
- Cinematic downsampling now blends in approximate linear light to reduce dark fringes on fine silhouettes. No change to the HUD scale, combat rules, saved progression, or wire protocol 27.

# Lantern Vale · 0.74 — The Cold Kiln

A new Reedbank campaign contract now gives V73’s class and wolf mechanics a job outside the arena. After earning the Warden Seal, find the firing ledger south of Reedbank Works, open the two cooling sluices, fight the Cinder Keeper, and return the report.

- The rebuilt firing ground includes a broken brick hearth, handwheel sluices, stone courses, and an ash-colored guardian with amber pulse and lane attacks. The keeper only targets participating characters and does not grant credit to bystanders.
- The saved contract pays **190 XP and 70 silver once**. During the fight, an actual **Assault pounce** and a **Guard intercept** earn an optional **24 Lantern Wolf XP** when the report is filed. The bonus is not required to complete the quest.
- **Explore-The-Cold-Kiln.cmd** starts a no-save tour at the ledger, with prerequisites ready. **Fight-The-Cinder-Keeper.cmd** opens the same encounter directly. **Explore-The-Cold-Kiln-Low.cmd** is the lighter preset. Use **E** at fittings, **P** for a walking route, and **Shift+B** to change wolf posture.
- **Start-Lantern-Vale-v74.cmd** opens the normal game. Existing saves load without migration; network hosts and clients must update together for protocol 27. Windows x64 files are unsigned.

# Lantern Vale · 0.73 — The Bond Trial

Try the three schools and the Lantern Wolf together in a live, no-save Warden arena. Aim at the Warden and attack to start; you can set a posture safely first. A paired clear requires a pounce that actually lands in **Assault**, damage the wolf actually intercepts in **Guard**, and a Warden defeat. The new slate-and-limestone arena, wolf model and command icons are part of the same playable run.

- **Shift+B:** cycle **Balanced → Assault → Guard**. Balanced keeps the old rules. Assault recovers pounce sooner and gives up passive protection. Guard blocks more but never pounces. The switch has a cooldown and cannot interrupt a wolf action. **N** heals; **Shift+N** casts Ember Ward when available.
- **Warrior:** land two strikes, then time Reed Flash to recover into the next strike sooner. **Archer:** Retreating Arrow through a real two-target line refunds 8 qi. **Magic:** Stone Ward absorbing within the first quarter-second brings Runic Bell back sooner. Damage formulas and costs outside these specific follow-throughs are unchanged.
- Extract the Windows ZIP and use **Try-Bond-Trial-Warrior.cmd**, **Try-Bond-Trial-Archer.cmd**, or **Try-Bond-Trial-Magic.cmd**. **1/2/3** starts a fresh run as another class; **F7** retries. The **Low** launcher uses the same encounter without Cinematic. The trial cannot write a profile or award campaign loot.
- **Start-Lantern-Vale-v73.cmd** opens the normal game, where posture and class improvements are also available. Existing saves default to Balanced. Update hosted clients and server together for protocol 26. The Windows build is unsigned.

# Lantern Vale · 0.72 — The Bell Court

The Western Shrine’s opening set has been rebuilt. At the same gameplay camera you now see a real open belfry and a cast bell, two thick curved roofs, a deep cedar porch, framed doors, stained stone steps, and a broad cut-stone court instead of the old stacked façade and painted circular seal. The produce counter stays in the world without its oversized canopy obstructing the entrance.

- Launch **Walk-Bell-Court-Cinematic.cmd** to visit the rebuilt court and speak to Elder Lin without writing to your save. **Walk-Bell-Court-Low.cmd** opens the same space with lower geometry and shading cost.
- Play normally from **Start-Lantern-Vale-v72.cmd**. This is a localized visual rebuild of the first playable district. It does not replace the rest of the valley, character meshes, or combat rules.
- Existing V71 profiles, quest routes, private host invitations, and protocol 25 are unchanged. The Windows x64 build is unsigned.

# Lantern Vale · 0.71 — Weathered Steel

V71 is a visuals and combat-readability pass, built on the V70 campaign and Floodmarks quest.

- **Characters:** The Warrior wears staggered, fitted armor plates and a continuous folded collar instead of tall, stacked breastplate bands. The three schools have different running arm carriage. The updated interface portraits are baked from their native 3D models.
- **Combat:** Weapon-led steel trails and planted impacts for Warrior, directional shaft and fletching for Archer, and grounded pressure cues and personal wards for Magic. The skill bar has distinctive class silhouettes and moves cooldowns away from the art. The unchanged server decides the outcome of each attack.
- **World:** Western Shrine and Jade’s street edges have fitted drain cuts and repaired stone shoulders. Moonwater’s moving surface samples the same sky as the horizon; depth and sediment show near shore. This is sky reflection, not a second scene rendering. Existing walkable routes, maps, quests and portal state are unchanged.
- **Play:** Extract the archive and run **Start-Lantern-Vale-v71.cmd**. **Try-Weathered-Steel-Warrior.cmd**, **Try-Weathered-Steel-Archer.cmd**, and **Try-Weathered-Steel-Magic.cmd** launch no-save sparring directly. Use **J / K / H** for attacks and **G** to guard. **F2** cycles performance presets and Quiet Effects is in Display & sound.
- Saves and network protocol 25 are unchanged. Windows x64 binaries are unsigned. This remains a playtest, not a commercial launch build.

# Lantern Vale · 0.70 — The Floodmarks

**A new exploration charter connects four regions beyond the waygate landings.** Find the survey desk south of Jade Pass after delivering Lian's mooring ledger. Copy the Moonwater tide line, read the calibrated Windglass shadow dial, and solve the reed-and-crown stonework at the Lantern Vault. File the completed charter at Jade Pass for **180 XP and 76 silver**.

- Each instrument is built into the world: a chart desk, marked tide pillar, indexed bronze dial and two carved seals. Their solid footprints, camera clearance and walkable approaches share one map.
- **P** guides a walk to the next stop. It chooses a useful unlocked waygate when it saves walking, but you still press **E** to cross. **L → S** opens the charter and its clues. The reed-and-crown clues are also visible at the actual seals.
- **Try-The-Floodmarks.cmd** starts at the desk in a no-save preview with the prerequisite routes unlocked. For normal progression use **Start-Lantern-Vale-v70.cmd**.
- Existing V69 saves and invitation files load without migration. Update the client and dedicated server together; network protocol is now **25**. This is an unsigned Windows x64 playtest, not a public release.

# Lantern Vale · 0.69 — The Waygate Road

**V69 connects four existing regions with two physical two-way portal routes.** The stone and timber gates have distinct architecture, approach courts, destination plaques and unobstructed landings.

| Route | Unlock |
| --- | --- |
| Jade Pass ↔ Moonwater Quay | Deliver Lian's mooring ledger at Moonwater Quay. |
| Windglass Observatory ↔ Lantern Vault | Finish the Lantern Oath, then claim Windglass Resonance from Suyin. |

- **M → K** opens the Atlas Waygate Register. It shows both ends and the real route by foot. Select a gate and press **Enter** to walk there. Then press **E** beside an open gate to cross. The Atlas itself never teleports you.
- Existing roads and Reed Bridge remain open. Portals cannot be used in combat, while carrying a Reed Crossing relief bundle, or in scored combat rehearsals. Safe arrivals preserve equipment, currency and quest progress.
- **Try-Waygate-Jade-Pass.cmd**, **Try-Waygate-Moonwater-Quay.cmd**, **Try-Waygate-Windglass.cmd**, and **Try-Waygate-Lantern-Vault.cmd** are standalone no-save tours with their route already unlocked. Use **Start-Lantern-Vale-v69.cmd** for normal play and progression.
- Existing profiles and private invitations still work. Upgrade the dedicated host and all clients together for network protocol 24. This playtest is unsigned and not a public-launch release.

# Lantern Vale · 0.68 — Stone & Shadow

Extract the Windows x64 ZIP and run **Start-Lantern-Vale-v68.cmd**. This pass changes the rendering and silhouettes you see at the normal game camera. It does not add haze, rebuild campaign rules, or sharpen the screen indiscriminately.

- **Valley:** the northern skyline uses connected escarpments, tilted rock shelves and staggered foothills instead of repeated steep cones. Compare the opening on **Explore-Western-Shrine-Cinematic.cmd** and its Low counterpart.
- **Daylight and materials:** softer highlight roll-off, drier seams and more matte roofing, fabric and timber. Lamp paper and sky retain their color without the same bright glare. No new pass, texture pack or required graphics tier. Fog Off still leaves the playable foreground clear.
- **Faces and gear:** subtler head proportions and eye treatment, with quieter cloth dyes and metal highlights. **C** inspects the actual game model.
- **Combat:** a less luminous Warden ring, ground-bound impact dust, and restrained hit marks. The danger boundary, timing, and Quiet/Low cues are still based on the same hit area. **Try-Wardens-Measure.cmd** remains a no-save rehearsal.

V67's quests, existing saves and private-host protocol v23 remain compatible. The Windows package is unsigned. Use **F2** to compare Low, Enhanced and Cinematic.

# Lantern Vale · 0.67 — Warden's Measure

Extract the Windows x64 ZIP and run **Start-Lantern-Vale-v67.cmd**. The character entrance shows native-model portraits, weapon emblems, real starting health, and each class's first art.

- **Western Shrine:** rebuilt cedar-and-bronze portico, layered stone feet, recessed altar, and carved lintel. The route to Elder Lin and Reed Bridge is unchanged. **Explore-Western-Shrine-Cinematic.cmd** and its Low variant open the real, walkable scene without touching campaign progress.
- **Reed Patrol:** Cutters have a distinct broad saber, Lancers carry a leaf-point spear with pennons, and Sappers have a more legible open lantern cage. Reach, collision, and combat timing are unchanged.
- **Warden's Measure:** in a saved solo adventure, finish Chapter I and choose an oath, then accept the challenge from Elder Lin. Parry the Warden once above and once at or below half health, then win without using healing items or Wolf Mend. Return to Lin for 220 XP and 70 silver, paid once. **Try-Wardens-Measure.cmd** is a separate no-save rehearsal with **F7** retry.
- **Measure performance:** **Measure-Shrine-Low.cmd** and **Measure-Shrine-Cinematic.cmd** write comparable 240-frame JSON reports at 1280×720. Wait for the window to close. The reports include p50/p95/p99 and missed frame budgets, not a minimum-hardware claim.

Existing solo profiles load without migration. Warden's Measure is solo-only and not awarded by hosted or rehearsal worlds. Private co-op remains on protocol v23. The Windows package is unsigned; run it after extracting, not inside the ZIP.

# Lantern Vale · 0.66 — Riverlight

**Start-Lantern-Vale-v66.cmd** opens the normal class entrance. Press **F2** or open **Settings → Graphics quality** to cycle **Low → Enhanced → Cinematic**. Cinematic keeps the HUD at display resolution and uses the higher-quality scene resolve and detailed outdoor shadows where supported. The separate Safe Window launcher still forces Low on startup.

- **Moonwater:** a carved tea-guild storefront and layered roof details, plank-built moored boats, and water shading and ripples around the hulls and wharf. Compare the same scene with **Explore-Riverlight-Cinematic.cmd** and **Explore-Riverlight-Low.cmd**, or enter the street from **Explore-Moonwater-Quay.cmd**.
- **Characters:** Warrior wears articulated hip armor, Archer has a laced riding sash, and Magic uses a split woven stole. The details follow the animated body. Use **C** to inspect your outfit.
- **Skills and interface:** the class cards, six-slot skill bar and desktop navigation use shared engraved symbols. Archer icons now show the bow and arrows rather than a folding fan. Warrior blade detail follows the animated weapon, Archer trails follow the resolved shots, and Magic's Bell and Ward get distinct runic effects. **Try-Moonwater-Trials.cmd** is the fastest no-save way to compare the three classes.
- **Compatibility:** this is the first broad visual milestone built from V65. Combat timings, progression and the v23 shared-room protocol remain unchanged.

The Windows ZIP is unsigned. Extract it first; its companion source ZIP contains all code and game assets. No campaign upgrade or save migration is required.

# Lantern Vale · 0.65 — Gatewatch

This playtest continues from the preserved **v0.63 Jade Gate** source. It does not recover or overwrite the unavailable v64 revision.

- **Start-Lantern-Vale-v65.cmd:** Choose Warrior, Archer, or Magic and open the normal adventure. Existing profiles and invitations are compatible; the shared-room protocol remains v23.
- **Enter-Bot-Court.cmd:** Fight 15 offline opponents with class-specific behavior and visibly signaled arts. Try parrying the committed attack instead of trading blows. Defeated fighters return after three game seconds. This arena does not change campaign progress or network ranks.
- **Explore-Jade-Gate.cmd:** Walk through the gate, past its new bronze-and-paper lanterns. Enhanced lighting adds their warm spill. The Low launcher keeps the models without the higher-quality light treatment. Neither launcher uses your character's save.
- **Try-Moonwater-Trials.cmd:** Test the three classes with the revised action presentation. Lock a foe with **Tab** or a click. Targeted skills show **Range** or **Cover** when the selected target cannot be reached. The badge is advisory: it does not block a key or click, and the simulation still resolves the attack.
- **Try-Lantern-Wolf.cmd:** Use the existing wolf kit in a no-save patrol. The trained companion, gear, settlements, and solo and hosted progression from v63 remain intact.

Extract the Windows ZIP to a new folder. Start with the provided launcher rather than running executables inside the ZIP. **Safe-Window.cmd** is available if you need a lighter start; **Check-Windows-Package.cmd** verifies the two executable checksums. The preview is unsigned. Do not disable Windows security tools.

# Lantern Vale · 0.63 — Jade Gate

Extract the Windows x64 ZIP into its own folder and run **Start-Lantern-Vale-v63.cmd**. To walk around the new gate without using your campaign save, run **Explore-Jade-Gate.cmd**. Use **Explore-Jade-Gate-Low.cmd** for a lighter preset. **F2** switches quality in play if saved settings override the launch mode.

- **World:** Jade Gate's wings now have shaped stone courses and buttress bands without narrowing the arch. Daylight has softer cloud highlights and a visible sun. Clouds drift on both presets; Enhanced adds moving patches of shade, rolling gusts on foliage, and close-up masonry weathering.
- **Travel and combat:** The camera and actor movement ease between updates. Click a visible enemy model or nameplate to lock on. A destination diamond marks where you're going; a jade chevron shows the next turn when the route bends. Manual and auto-attack locks have different ground markers. Quiet Effects holds the destination marker still.
- **Compatibility:** Existing saves, combat timing and network protocol are unchanged. The Windows archive includes both client and server. The complete source and assets are separate. No Linux binary is included.

# Lantern Vale · 0.62 — Silverpass Springs

Extract the Windows x64 ZIP into a new folder and start **Start-Lantern-Vale-v62.cmd**. For a no-save walk through the real Silverpass lookout, open **Visit-Silverpass-Springs.cmd**. **F2** switches graphics presets if saved settings override the launcher. Right-drag to orbit; click the ground or use WASD to move.

A cliffside stone spring house, dark cedar shutters, a slate roof, and a reflective basin now frame the lookout. North-facing cliffs have separate drainage channels, and the higher preset varies dry and damp terrain materials. The lookout's original travel routes and collision are untouched.

- **Combat and motion:** guarding during a retained combo no longer briefly resets the grip. Each class visibly braces in a different way, defensive effects follow the actual equipment, and Magic's primary art now renders its missing rune strokes.
- **Interface:** compact shortcuts stay visible when they fit; the target header shows real HP and cast timing. Skill slots explain low Qi or safe-zone restrictions without changing what the keys and clicks do.
- **Characters and wolf:** sculpted ears, laced Warrior armor, fitted Archer bow bindings, and heavier overlapping wolf fur. The wolf now settles into a distinct brace, recoils when guarding, and follows through on landing after a pounce.

**Try-Moonwater-Trials.cmd** starts a real practice fight, **Try-Lantern-Wolf.cmd** starts a patrol with the companion, and **Walk-with-the-Wolf.cmd** gives you a safe way to inspect the wolf. The client, self-hosting server and launchers are in the Windows archive; the source archive contains all game assets, tests and tooling. No Linux binary is included in this release.

# Lantern Vale · 0.61 — Moonstone Court

Run **Start-Cinematic-Lantern-Vale.cmd** after extracting the Windows ZIP. It opens the normal class entrance with Cinematic rendering enabled. **F2** switches between the existing Low preset and the higher-quality view. On Linux, add `--cinema` when launching the client.

Western Shrine now has an inset bronze moon lattice, separate warm backing panels, and a wider moonstone seal set into the real court. Doors, navigation, saves and combat are unchanged.

Cinematic lighting refreshes a detailed shadow projection around the traveler when they enter a different part of the map. It reuses the old shadow atlas and leaves its distant field untouched. Grazing stone, wood and roof views get directional texture filtering, and the oversampled scene is resolved before drawing the HUD. Low does not run these passes. Cinematic uses more GPU work than Low.

# Lantern Vale · 0.60 — Moonwater Trials

Extract the Windows ZIP and run **Try-Moonwater-Trials.cmd** for a live, no-save fight. Pick Warrior, Archer, or Magic from the right-hand panel (or press **1/2/3**). **J** attacks, **K/H** use arts, **G** guards, and **F7** retries. You can still enter from **Try class** at the start screen.

The fight readout now leaves more of the action visible. Rival health and guard cues stay together; class switching and retry have their own controls. Secondary skills show the remaining fraction of their real recovery.

Moonwater's fighting court has a deeper bell pavilion and new paving. The three classes have distinct equipment silhouettes and revised attack motion, and skill trails are kept tight to the cast. The wolf has revised movement, bite and brace animation. Use **Walk-with-the-Wolf.cmd** to see it up close. Saved progress, multiplayer compatibility, and the combat rules are unchanged.

# Lantern Vale · 0.59 — Wolf and Stone

Extract the Windows archive and run **Walk-with-the-Wolf.cmd** for a playable, no-save stroll at Silverpass. Right-drag to orbit and click the companion icon to rest or call your wolf. **Try-Lantern-Wolf.cmd** opens a real patrol fight with Pounce, Guard and the trained companion system. **Explore-Jade-Pass-Market.cmd** opens the new market frontage.

The wolf has an adult silhouette: a stronger shoulder and neck, shorter ears, a square muzzle, a moving jaw and longer legs. The old bright blanket and lantern tack are gone. Narrow leather and metal fittings leave the coat visible. The new companion HUD card and Pack show whether your wolf is out, its XP, and available commands. All prior companion progress stays intact.

Kingfisher Post has a recessed timber gallery and loading aisle, the market has deeper masonry arches and new paving, and the lookout has two animated springs set into its rock face. Outdoor materials have cooler shade and more distinct daylight. Navigation, save fields and the network protocol are unchanged.

# Lantern Vale · 0.58 — Wolf of the Eastern Ridges

On Windows use **Start-Lantern-Vale-v58.cmd** to open the class entrance. **Fight-Reed-Patrol-Low.cmd** opens the real patrol without a campaign save. **Explore-Living-Road-20.cmd** opens the offline world with 20 AI travelers. In these rehearsals, **WASD** moves, **right-drag** orbits, **J** strikes, and **K/H** use your class arts.

The eastern horizon now has folded stone spurs on either side of the open customs valley. Boots stay planted through turns instead of sliding as the body rotates. The free arm and weapon hand move differently, Magic carries the staff closer to the body while running, and the Archer's bow follows the upper back. The faces have revised lips, chin, eyes and lower-face lighting. Monsters retain compact nameplates whenever they're alive and visible within the selected graphics preset's model range. Nearby combat still shows health and warnings separately.

Run **Try-Lantern-Wolf.cmd** for a live fight with the new companion. The wolf replaces the old fox model, retains your trained companion and its XP, and still pounces, guards, heals and unlocks Ember Ward. Existing `--fox-patrol` scripts remain accepted. The new `--wolf-patrol` flag opens the same no-save practice.

Offline travelers start across ten districts, take different routes at normal movement speed, and stagger courier stops. Scouts still hunt, earn loot and train companions. This does not add server-side bots. Existing saves, terrain collision and wire version are unchanged.

# Lantern Vale · 0.57 — Cloud Terrace

Extract the Windows ZIP and run Start-Lantern-Vale-v57.cmd. To see this pass immediately, run **Visit-Cloud-Terrace.cmd**. That launches the real, walkable Silverpass Lookout in the higher-quality preset without opening or writing your campaign save. You can walk back toward Reed Road. In the campaign, open the atlas (M), select Silverpass Lookout, and walk there normally.

The Lookout has a new two-tier cedar gallery, dressed-stone court, incised edges, bronze details, paired paper lanterns, and an articulated slate escarpment. New surface normals for nearby timber and rock apply across existing outdoor regions on Enhanced. Low now anchors the local player’s shadow to both boots and their moving body. Distance tint is limited to ridge terrain, not roads, characters, or the HUD. The Enhanced-only pine that blocked the lookout’s approach view has been moved off the route. Existing collision, routes, save formats, and online rules are unchanged.

# Lantern Vale · 0.56 — Class Trial

Extract the new Windows ZIP into its own folder. Run Start-Lantern-Vale-v56.cmd to open the class entrance. **Warrior**, **Archer**, and **Magic** are the three named cards. Select one, then enter the saved adventure or **Try class**. Try class is a real fight against a rival in Moonwater Quay, never an animation or a campaign save.

The Trial has a rebuilt slate court and bell gallery, class-specific hints, live opponent health, real attack warnings, a retry button, and a direct **Return to classes** button. In the trial use 1/2/3 to change class and F7 to retry. Left-click chooses foes or walks, right-drag orbits. Existing campaign saves and wire version remain unchanged.

# Lantern Vale · 0.55

Extract the Windows ZIP and run **Enter-Bot-Court.cmd** for the arena, or click **Bot Court Arena** on the title screen. From solo play press **0** or click **Arena** to open Activities. Left-click a character to select them or the ground to walk. Right-drag to orbit.

**Classes:** Warrior is the close-range sword fighter, Archer uses a recurve bow with targeted Moonshot and a piercing retreat, and Magic uses a staff with area spells and defensive wards. The same saved characters map to their new names. Update hosts and clients together (wire v23).

Press **C** or click your portrait while safe, then **Next style**. Each class remembers its own appearance on this computer. Five cosmetic finishes reuse real equipment models and do not affect stats, unlocks, or loot. You can also leave your appearance matched to equipped gear.

AI travelers and arena fighters now move at normal walking speed. Offline settlements vary where AI arrive and which stops they visit. Every on-screen AI with clear sight gets a nameplate; names are staggered when actors cluster. Off-camera and wall-obscured characters do not get labels.

# Lantern Vale · 0.54

The normal solo world now starts with **10 AI travelers** who walk, deliver parcels, and hunt ordinary raiders in the same world as your character. You can start exploring or take Mei's courier job without accepting Elder Lin's story. Press **M** for the atlas. Hero progress saves; AI progress does not, and campaign targets remain yours to fight. This change does not add bots to hosted servers or convert court practice to online PvP.

**Windows:** extract the ZIP and run `Play-Lantern-Vale.cmd`. Choose **Begin adventure** for the saved solo game, or **Arena & AI Travelers** for offline activities. While in solo play, click **Activities** in the lower-right, or press **0** (zero). No server or second launcher is needed.

- **Bot Court Arena** starts with 15 AI fighters. Press **Tab** to pick a target, **WASD** to approach, **J** to strike, and **G** to guard. The corner radar shows actual fighter positions: white is you, gold is your current target, jade are other fighters.
- **Living Road** starts with 20 AI travelers. The top-left card shows the nearest traveler's live position and one-click directions to their current location. Travelers keep moving, so the route does not keep chasing them.
- Open **Activities** again to change practice modes or return to your adventure. Activities never write campaign progress or online ranks. A solo adventure opened before practice resumes in place.

# Cedar Gate · 0.53

Western Shrine's main hall now uses a deep cedar entrance, separated screens, a bronze censer and a stepped tower rather than the previous facade. The temple still sits on the same route and the underlying quest, doors, shops and collision remain compatible. The north and east horizon geometry has been reworked into separated ridges, rock shelves and forest slopes.

Elder Lin and Mei have distinct headwear, faces and cloth silhouettes on the existing rigs. The opening camera brings the first conversation closer, eases back out on the road, and yields to your own camera controls. Plum petals are local to the existing trees instead of a screen effect; Quiet Effects hides them.

Windows: extract the archive, then open **Guided-Adventure-Low.cmd** for regular saved play on Low. Linux: `./linux-x64/lantern-vale --adventure --low`. Start at the shrine, **E** to speak with Lin, **P** for the bridge route. Existing saves and multiplayer still use the unchanged world and wire protocol. The substantive rebuild in this version covers the opening district, its two lead NPCs, and the surrounding horizon, not a replacement of every region.

# Reed Resolve · 0.52

A perfect guard now opens a **riposte** against the raider who actually struck. Watch the target's cast bar: press **G** on the final parry cue, then land **J** on that raider within **1.4 game seconds** to deal **8 extra damage**. An early guard only reduces the hit. Swinging at another enemy doesn't spend the window, but taking an unblocked hit or letting the timer expire ends it. This works in the regular adventure, not just the rehearsal. It doesn't change existing save files.

The three schools now shift weight through their foot plants, move differently during a dodge, and have distinct primary art trails tied to the real animated weapon or ground contact. Facial forms and eyes have been refined without adding a render pass or changing the game's character rigs.

On Windows open **Fight-Reed-Patrol-Low.cmd** for no-save practice. Linux: `./linux-x64/lantern-vale --reed-raiders --low`. Use **Tab** to select a foe, **G** to guard, **J** to strike, **K/H** for arts, and **Space** to dodge. Restart with **F7**. This is a playable combat and character-art update, not a change to world capacity or a finished commercial MMORPG.

# Silk & Timber · 0.51

New 3D art is part of ordinary gameplay, including in older saves. The three schools now have distinct coat silhouettes: Jade Blade has a deep waxed mantle and split storm skirt; Mist Fan has a longer draped rain collar and loose back ribbons; Stone Staff has overlapping shoulder lames with brass edging. The new pieces move with the existing joints and do not change attack timing or damage.

Cutter, Lancer and Sapper carry different skinned harnesses. Western Shrine has projecting carved roof brackets, deeper shutter panels and gallery joinery. The shared pine generator distinguishes mature broad crowns, narrower spires and ridge-bent trees while reusing the existing bark and needle textures. The changes leave navigation and collision alone.

Open a regular game to see the characters in motion. The no-save **View-Silk-and-Timber-Jade.cmd**, **-Mist.cmd**, and **-Stone.cmd** launchers open the existing in-engine outfit camera. **Fight-Reed-Patrol-Low.cmd** opens the live patrol to see the new raider details. This is an art upgrade to selected player, patrol, shrine and forest assets, not a replacement of all faces and buildings.

# Hearthlight · 0.50
The shared renderer now separates sunlit surfaces from cool skylight and grounded contacts. Slate, timber, masonry and cobble joints have different surface response. Low uses inexpensive reflected highlights for cloth, leather and hardware; Enhanced retains detailed material normals and cloth relief. Five existing Low resolve samples now smooth one-sided silhouettes without blurring the HUD. The river has darker channels and brighter shallow banks, and vault materials keep their cool stone and warm light. Combat strokes have a narrower luminous core and a less opaque edge; timings and warnings are unchanged.

Silverpass Lookout has a rebuilt pavilion front: a stepped stone sill, fitted railing, recessed panels, timber roof brackets and raised slate seams. The final reed ditches stop short of the approach; ground collision and camera bounds are preserved. **Visit-Silverpass-Lookout.cmd** starts a no-save walk in the real courtyard; the **-Low** launcher uses the lighter preset. Linux: `./linux-x64/lantern-vale --lookout-walk --low`. The lookout is still reachable on foot in the normal game.

Living Road and the existing saves and net protocol remain compatible. This is a renderer and selected-scene art pass, not a replacement of every character and environment asset.

# Living Road · 0.49

**Windows:** Extract the ZIP and run **Explore-Living-Road-20.cmd**. The 10- and 15-traveler launchers are included too.
**Linux:** `./linux-x64/lantern-vale --living-road 20 --low`.

This starts a new, local **no-save** adventure. Use **WASD** to walk, **E** at an NPC, and **L** for the quest journal. Begin with Elder Lin or walk east to Kingfisher Post to watch the couriers. The HUD shows how many AI travelers have delivered their parcels and how many scouts are out hunting.

- AI travelers are labeled and walk at player speed. They take real parcel jobs from Mei and deliver to Ren or Wen through the same quest interactions as the player. Carried linen is visible on characters. Town travelers continue their rounds afterward.
- Scouts cross Reed Bridge, fight ordinary raiders, earn XP and loot, and can sell iron and replenish supplies with Wen. They don't attack or draw the three chapter captains or bosses. Your own progress and spoils still require your participation.
- These AI do not trade with other players, manage equipment, or enter the online world. **Practice-Bot-Court** still opens the original unranked AI arena. Launch the normal game for persistent solo play or existing multiplayer.

# Bot Court practice edition · 0.48

This standalone native build is based on the delivered Highwatch v0.46 source. It does not contain the unpublished Iron Lotus v0.47 or replace your current campaign or server.

Extract the Windows ZIP and open **Practice-Bot-Court-10.cmd**, **-15.cmd**, or **-20.cmd**. Linux: `./linux-x64/lantern-vale --bot-court 15 --low`. Choose 10–20 bots. All rivals are explicitly named AI.

Use **WASD**, **Tab** to select a rival, **J** strike, **K/H** arts, **G** guard, **Space** dash; **Q/F** orbit. Earn 10 points per knockout. Fighters return in 60 simulation ticks (3 game seconds), with one second of spawn protection. The bot court uses shared player/bot combat rules within the rehearsal, but does not modify normal campaign combat. Bots walk and dash at normal player speed and choose offensive/defensive actions no more often than once every 27 ticks, vs the normal eight-tick basic strike recovery. Bot Court rivals do not leave the practice arena.

No progress or results are saved and no bots join real servers or rankings. Return to the title to leave the practice court.

# Lantern Vale: The Reed Road | Playtest 0.46

A playable, native 3D Rust wuxia RPG prototype. Original setting, characters and story. The Silkroad/TLBB influence is the martial-world adventure, not their code, maps, art or characters.

## v0.46: Highwatch

Use **Fight-Reed-Patrol.cmd** or **Fight-Reed-Patrol-Low.cmd** to play the rebuilt Reed Road encounter without affecting your save. On Linux use `./linux-x64/lantern-vale --reed-raiders`; add `--low` for the lighter preset. The scene also appears on the real Reed Bridge quest route.

- **Tab** locks a nearby foe. A Reed patrol threat eases the camera higher so the player, enemy and ground warnings fit in the same view. **V** switches between the elevated combat view and the lower view; **Q/F** still orbit, and the mouse wheel still zooms.
- The target’s HP and timed attack cue stay along the top of the screen instead of covering the fight. Actual attack areas, dodge and guard timings, the save format and the client/server protocol have not changed.
- **J** strikes, **K/H** use arts, **Space** dodges, and **G** guards. **F7** restarts this rehearsal. The playable road and loading court stay connected to Silverpass and the main quest.

## v0.45: Ascension

Open **Walk-to-Silverpass-Lookout.cmd** and use **M** to pick Silverpass Lookout on the existing atlas. It routes through a playable ground-level stone apron beside the cliff. The higher terraces are part of the mountainside backdrop.

Saved play has a traveler cap of **100** and a Lantern Fox cap of **120**. Existing levels 1–10 keep their requirements. An older level-10 character with saved banked XP applies it once along the expanded curve. The early fox ranks use the original XP thresholds; continued fox victories unlock stronger pounces, marks, healing and wards. Level 30, 60, 90, and 120 add Qi recovery to a strike against the foe it marked, with a matching harness clasp.

**Try-Ascension-Caps-Low.cmd** is an explicitly seeded, local no-save playtest: a traveler at 99 and a fox at 119 fight normal Reed patrol enemies to exercise the actual level-up and drop logic. It cannot unlock these ranks or items in another save or online room. Launch normal play for an ordinary campaign.

## v0.44: Daybreak

The Windows ZIP includes four no-save graphics previews: **Visit-Daybreak-Jade-Pass.cmd**, **Visit-Daybreak-Moonwater.cmd**, **Visit-Daybreak-Highlands.cmd**, and **Visit-Daybreak-Low.cmd**. The first three start windowed in Cinematic with distance fog off. Low opens Moonwater's waterfront using the reduced-cost preset. On Linux substitute `--market`, `--waterfront`, or `--wild` on the command line. Use `--cinema` or `--low` with the preview you want.

Daylight and shaded faces now receive different sky and ground light, with more visible bedrock, wet stone, and reflected sky on water. Low draws clouds from a smaller version of the same licensed texture and preserves mid-frequency stone and cloth detail when scaling its 75% render to window size in the standard desktop range. The HUD stays at native resolution, and Low uses a small static contact map instead of the Enhanced depth resolve. Pass `--no-edge-smooth` to disable the scene detail resolve while comparing GPU performance.

**Try-Daybreak-Fittings.cmd** opens the Pack in a local, no-save room where all five gear choices are available to compare and try. Equip an item to see its real fitting on the character. Normal saved progression still unlocks gear through its existing requirements. On Linux use `--fittings --school jade`, or choose `mist` or `stone`.

## v0.43: Silverpass
**Try-Silverpass.cmd** opens the East Reed road with the Cinematic preset. **Try-Silverpass-Low.cmd** starts the same no-save encounter windowed with Low settings. On Linux use `./linux-x64/lantern-vale --fox-patrol --cinema` (or substitute `--low --windowed`).

Click the fox crest next to its XP bar to call or rest your fox. Click **Mend** when wounded, or **Ward** at Level 3. The original **N** / **Shift+N** shortcuts and **I → 6** fox skills page still work. Pounce prioritizes your selected foe among enemies you've already hit. A different player's killing blow now clears your mark immediately. Crossing into Silk Gate also clears old overworld pet actions without dropping earned levels.

The East Reed approach now has sheltered customs galleries, a roadside drainage channel, and distinct silhouettes for Cutters, Lancers, and Sappers. Hero turns and stops carry body weight rather than pivoting the entire model. J and K are still governed by the same combat rules; their grip transitions and effects follow the weapon motion. The HUD's octagonal icons and selected-enemy nameplate carry through both graphics presets.

**Measure-Silverpass-Low.cmd** writes a short no-save 1280×720 local benchmark to `Silverpass-Low-Frames.json` beside the launcher, then closes by design. Run it from an extracted, writable folder. The report measures frame intervals on the machine running it and is not a full-session performance guarantee.

## v0.42: Emberbond

Open **Try-Emberbond.cmd** or **Try-Emberbond-Low.cmd** for a no-save patrol with a fresh Level 1 fox. On Linux run `./linux-x64/lantern-vale --fox-patrol`. Turn on **Auto** or fight normally. The fox earns its own XP when it is called and you contribute to an eligible defeat. Ordinary raiders are worth 12 fox XP: the first tier unlocks at 22 and maximum Level 3 at 54. Dismissed foxes, spectators and scored practice contracts don't earn this XP.

- **Level 1:** Auto pounce, passive guard, and **N** to mend wounded health.
- **Level 2:** Ember Mark. A landed pounce makes your next normal strike against that enemy deal 6 extra damage. The mark lasts up to 3.3 seconds; it cannot benefit someone else's strike.
- **Level 3:** Ember Ward. Press **Shift+N** to protect the next unguarded hit within four seconds. It blocks 65% up to 22 damage, has a 12-second recovery, and doesn't stack with the fox's automatic shield. A successful manual parry doesn't spend the ward.
- Pet XP persists in the campaign and invited worlds. Older saves keep their previously earned fox level in a one-time migration. This version uses protocol 21 on both client and host.

## v0.41: Foxguard

Open **Try-Lantern-Fox-Combat.cmd** or its Low launcher to start beside a trained fox in the real Reed Patrol encounter, without changing your save. Linux: `./linux-x64/lantern-vale --fox-patrol --school jade`. In the campaign, earn the Warden Seal and call the fox from **I → Pack**. **N** still requests healing.

- The fox pounces on a monster after you land a hit. It will not initiate a separate fight, chase out of range or hit through walls. A Level 1 fox deals 9 damage per landed pounce, with a 3.6-second recovery between attempts.
- An active fox also blocks part of one unguarded monster hit, up to its level-based guard limit (11 HP at Level 1), then recovers for 10 seconds. Timing your own guard still matters. Automatic fox support isn't used in scored patrol contracts or quay sparring; automatic fox combat help disqualifies a Warden solo record.
- The same release includes the **Auto** switch: it really chases nearby eligible enemies while enabled, the XP strip updates below your skills, and the **Bag** collects real drops. Character clothing, weapon geometry, and school moves were updated.
- Campaign saves from earlier versions load normally. The fox's current pounce and guard timers don't persist. Host and client use protocol 20.

## v0.40: Field Spoils

Open **Try-Auto-Combat-and-Loot.cmd** (or its Low launcher) for a fresh local Reed Patrol rehearsal. The patrol uses normal combat and real item drops; practice progress never touches your regular save. On Linux run `./linux-x64/lantern-vale --reed-raiders --school jade` and add `--low` if desired.

- Click **Auto** beside the ability bar or press **Shift+J**. While enabled, it can choose nearby visible enemies, walk into normal strike range, and start fighting. It stops at terrain and a local pursuit limit. Manual movement, defensive actions, skill casts, chat and menus pause it; click **Auto** again to turn it off. It never activates special encounters that require your participation.
- The XP bar below your skills tracks the amount needed for the next level; maximum-level characters show the cap instead of an infinite goal.
- Click the **Bag** icon or use **Shift+I** to see real drops. **I** still opens equipment. Eligible contributors receive their own items automatically rather than racing to the body. Reed Salve heals up to 32 HP; sell spare spoils to Wen at Jade Pass.
- Real campaign and invited-host progress retain gear, the journal, level and the new bag. Update both sides for protocol 19. Back up a save before downgrading after earning items.

## v0.39: Grounded light

The outdoor renderer now reads the main player's actual animated rig to project soft ground shadows on Enhanced. It follows boot placement and crouches without a second geometry pass. Low keeps a simple contact under the player's feet. Daylight metal and foliage separate through material response rather than a full-screen tint, extra fog, or bloom. The gameplay and save format are unchanged from 0.38.

Open **Explore-Jade-Pass-Market.cmd**, **Explore-Moonwater-Quay.cmd** and **Storm-Antler-Rehearsal.cmd** to see the outdoor changes. **F2** swaps the graphics preset. The Vault and other existing launchers are still included. See `ART-DIRECTION.md` for the visual acceptance rules.

## v0.38: The Bronze Ward

Windows: extract the archive and open **Enter-Lantern-Vault.cmd** or **Enter-Lantern-Vault-Low.cmd**. Linux: `./linux-x64/lantern-vale --vault` (optionally `--low`). Talk to the tender (**E**), follow the route (**P**), and raise the ward (**E**). Fight the keeper, then return to claim the Ward Pendant. **F7** starts a fresh rehearsal, and **1 / 2 / 3** change schools. The rehearsal cannot read or write campaign progress.

- Crossed lines leave diagonal gaps. Step sideways out of a straight sweep. The warning shape matches the real damage area. Below half health, the keeper uses two faster sweeps and then a cross.
- A late **G** perfect parry opens the keeper for **1.8 seconds**. During the opening, strikes and arts deal **40%** more damage, rounded down. Move out early if guard is on cooldown. A normal block or sidestep does not open its armor.
- Pressing **J** just before the previous strike recovers now buffers one strike. Changing your target, guarding, dashing, using an art, or opening a menu cancels the buffer.
- In the campaign, the vault remains a shared encounter after Windglass. Earn and equip its pendant through regular progression. Update both client and server for protocol 18. Existing solo progress is compatible; keep a backup if you want to return to an older build.

## v0.37: Stormwatch

Open **Storm-Antler-Rehearsal.cmd** or **Storm-Antler-Rehearsal-Low.cmd** and press **E** to challenge the guardian. **1 / 2 / 3** switch between Jade Blade, Mist Fan, and Stone Staff in a fresh rehearsal. **F7** restarts the fight. The rehearsal cannot read or write your campaign save. On Linux use `./linux-x64/lantern-vale --wild --school mist` and add `--low` if you want the Low tier.

- For a rush, move across the marked lane. For the ring, move into its unmarked center or beyond its outer edge. The marked space is the actual damage area.
- A **perfect G parry** or a **third landed J strike during the warning** opens the guardian for **1.5 seconds**. During the opening it stays put and takes **35% more strike and art damage**, rounded down to a whole hit point. Ordinary blocks do not open its guard. Below half health it speeds up and alternates two rushes with a ring.
- The same encounter rules apply to the roaming hunt in the world. Bystanders are still safe, and only a participating hunter who lands a hit earns a Storm Pearl. First real victory binds the pearl for +8 maximum health; the rehearsal does not persist rewards.

## v0.36: The Lantern Oath

Open **Start-Reed-Road-Chapter.cmd** to play on a separate **Reed Traveler** profile (the same profile resumes next time). **Guided-Adventure.cmd** resumes Wanderer. **Guided-Adventure-Low.cmd** keeps that same profile with the Low graphics tier. You can also name a new hero on the title screen. On Linux the named-profile command is `./linux-x64/lantern-vale --adventure --name "Reed Traveler"`.

The opening now asks you to clear the three captains actually holding the bridge. Beating the same raider after a respawn or fighting an unrelated camp no longer advances the chapter. Captain credit survives closing and relaunching the game. In-progress hunts from older versions keep their existing count-based rules; other earlier saves carry over.

After you return with the Warden defeated, the lantern beside Elder Lin lights on your character's trail, and you can choose the Vanguard or Wayfarer oath. The lantern also remains lit after you reload. On shared servers this light is a personal sign of your campaign progress, not a server-wide event.

At the Western Shrine the road opens onto a deep, timber-and-stone porch with a circular votive chamber. Lin unfolds a map as he speaks, and the vendors handle their own trade props instead of repeating a generic gesture. The east crossing uses real recessed stonework and a two-sided passage. These are native meshes, not a screenshot filter.

Combat keeps the same server-checked damage areas and guard rules. Captains anticipate differently, and a confirmed final hit now produces a short grounded fall on them and the Iron Warden. **Settings → Quiet effects** removes most strike particles and the animated fall without changing combat.

## v0.35 graphics and Reed Contracts

**Enhanced** now grounds objects using actual scene depth before drawing the HUD. Ridge silhouettes, plants and hero materials also changed. **F2** switches presets; Low avoids the depth resolve and the fine material relief. If Enhanced is too heavy, use Low or launch with `--no-contact-ao`. Cinematic mode still uses its existing resolution cap.

**Play-Reed-Contracts.cmd** opens three tactical runs. **1 / 2 / 3** choose Sweep, Crossfire or Reinforcements, and **F7** retries the selected run. Each uses the actual combat rules with its own enemies or waves. Time, damage and parry medals are local run results; there are no log-in rewards, timers forcing you to return, or changes to your campaign save.

## Play the rebuilt opening chapter

Open **Guided-Adventure.cmd** to begin or resume your private solo chapter. The top-right route card says **Begin oath**, **Report**, or **Light lantern** when you are close enough to Elder Lin, and offers **Guide** when you need a route. **P** starts or stops the displayed chapter route; moving manually or completing the current objective stops it. The Atlas still opens with **M**.

Open **Fight-Reed-Patrol.cmd** or **Fight-Reed-Patrol-Low.cmd** if you want to try the enemies immediately without touching a save. Read the warning: step around a Cutter, sidestep the Lancer’s lane, and either leave the Sapper’s circle or interrupt it with **J** while the prompt is active. **F7** resets only the rehearsal.

## Moonwater Sparring

Open **Moonwater-Sparring.cmd** for a live fight against a Reed Raider from closer to the side, or **Moonwater-Sparring-Low.cmd** for the same fight on Low. Use **J** for the three-hit sequence, **K** and **H** for your arts, **G** for guard, and **F7** to restart immediately. Q/F orbit. This is a local rehearsal and does not write a campaign save.

Press **1 / 2 / 3** or click the school chips in a larger window to switch to Jade Blade, Mist Fan, or Stone Staff in a fresh local round. The rival uses a different school’s appearance; its attacks still follow the normal rival simulation. The timer starts at first contact and freezes on the actual result. You can also open **Practice-Mist-Fan.cmd** or **Practice-Stone-Staff.cmd** directly.

The native command is `lantern-vale --sparring --school jade` (or `mist` / `stone`). The normal campaigns use the same improved outfit and actions for each school.

## Play on Windows

1. Extract the full archive before opening anything.
2. Open **Guided-Adventure.cmd** in the extracted folder to start or continue a Jade Blade chapter next to the trail. For a different school or name, open `windows-x64/lantern-vale.exe` and choose **Begin adventure**. No server needed.
3. Open **Explore-Jade-Pass-Market.cmd** for a no-save walk through the rebuilt district. `windows-x64/Practice-Iron-Warden.cmd` opens a boss rehearsal, and `windows-x64/Play-Jade-Pass.cmd` starts by the trade gate. These previews leave your normal solo save untouched.
4. Press **E** by Elder Lin to start. Press **M**, pick a landmark, then **Enter** to walk there. Clear the raiders, report back, defeat the two-phase Iron Warden, and return to choose an oath. The chapter and your reward resume after closing.

The preview executables are unsigned. Verify the package's checksums if you wish; source builds are included. Do not disable OS security tools to run a preview.

| Control | Action |
|---|---|
| WASD / arrows or left-click on the ground | Move relative to camera or route around obstacles toward a point |
| M or click the minimap | Open the live atlas; select a landmark and press Enter to walk there |
| F4 near Reed Crossing | Walk to the current field-event depot or skiff landing |
| F5 | Track the Storm Antler on the atlas |
| F6 / Z | Reedbank workbench and routes / use a crafted Linen Compress |
| F7 | Company ledger on a saved invited host; resets only in the solo combat rehearsal |
| F9 | Open the party panel on a saved private host |
| J | Basic strike; hits the nearest foe in range |
| K | School art; costs qi |
| H | Second school art; distinct tactic and separate cooldown |
| N | Ask your called Lantern Fox for aid when wounded |
| G | Guard an incoming hit; time it just before impact to parry |
| B | View school mastery; 1/2 select Precision/Flow when eligible |
| Y / U | Equip Vanguard / Wayfarer at Elder Lin after the chapter |
| Space | Dash in your current facing direction |
| R | Heal with a tonic |
| E | Speak to nearby Elder Lin |
| Q / F, wheel / V | Orbit and zoom / toggle lower camera |
| C or click your portrait | Inspect your character. Use Outfit or Face, Q/F to orbit, wheel to zoom, and C or Esc to return |
| F2 / F3 | Low/Enhanced graphics, frame-rate counter |
| F8 / F10 / F11 | Cycle distance fog / display and sound settings / fullscreen |
| F12 | Mute or unmute sound effects |
| L / I | Open the quest journal / traveller’s pack |
| Tab | Cycle nearby enemy targets, then return to auto-target |
| T | Equip or unequip the Warden Seal when out of combat |
| F1 / Esc | Controls / pause or close the active panel |

## Companies and market stewardship

Open **F7** on the same saved invited host. Create a Company charter with a short name, or review and accept a leader's invitation. Creating a Company doesn't join anybody else by default. The roster distinguishes online and offline members, leaders, and contributors to the next charter term. Leaving is explicit. If the leader leaves, the oldest remaining member takes over. An empty Company closes. Membership persists; unaccepted invites do not.

A Company with at least two members can earn a five-minute market term when **two different current members** each deliver a legitimately crafted lantern kit to Wen. The board shows which Company is steward and the time remaining. During its term, Wen charges **one silver less for a tonic for everyone**, not just Company members. This adds to the existing supply-event price without closing or locking the public road. A term cannot be stacked or extended by making more deliveries; it ends early if its Company falls below two current members.

To try with existing profiles, use distinct invitation files, upgrade both client and server, and keep the same host directory. The board and model can be previewed offline, but charters, invites and awards require an authenticated private host. Companies are not territory ownership, ranked play or raids.

## Trade at Jade Pass Exchange

Direct barter uses ordinary workshop goods, not real money, paid currency, public auctions or mail. On a **saved invited host**, meet another invited traveler at Jade Pass Exchange. Press **O** to open Trade or choose the Exchange marker in the atlas. Both travelers must stay close, out of combat and outside Silk Gate.

1. Select the other traveler. Choose what to give and what to receive: 1–6 units of two different materials or workshop goods.
2. Review the exact exchange before sending. The offer does not reserve either stack. The recipient can accept or decline; the sender can cancel. Closing the panel is not consent. Offers expire after 30 seconds or when the travelers separate or disconnect.
3. On acceptance, the host checks both current bags and stack limits. It commits both changes and two private receipts together or does not report a successful trade. Trade offers don't survive a restart; completed swaps do.

**Explore-Jade-Pass-Exchange.cmd** is a no-save look at the new pavilion. It does not spawn fake traders or change inventory. Update both client and host, and keep a backup of the old host directory before upgrading.

## Reedbank Works

Press **F6** in town to find the workbench, two reed patches and two clay deposits. Follow a route, then use **E** at a marked gathering spot. Each claim empties that spot for 18 seconds across the private world; look for the changed bundle or deposit and the regrowth timer. At the workbench, select a recipe and confirm explicitly to spend its materials.

- **Linen Compress:** two reeds. Press **Z** when injured to recover up to 35 HP. Trying the action at full health will not spend the item.
- **Kiln Lantern Kit:** one reed and two clay. Take it to Wen and press **X** near his stall to earn 12 silver if his shared lantern order is open. He reopens the order after 60 seconds. The older parcel and tonic interactions still use **E**.
- The work panel records recent actions in your own receipts. Solo inventory and invited host inventory save; guests remain temporary. After a private host restart only the remaining wall-clock regrowth and commission times come back, not unfinished movement or NPC poses. Potter Yue moves between his kiln and bench on a common cycle; the bench remains usable while he is away.

**Explore-Reedbank-Works.cmd** starts a separate no-save rehearsal near the bench. Play the normal campaign or a saved invited profile to keep what you make.

## Iron Warden solo duel and workshop

Open **Fight-Iron-Warden-Jade-Blade.cmd**, **Fight-Iron-Warden-Mist-Fan.cmd** or **Fight-Iron-Warden-Stone-Staff.cmd** to enter the live fight without a setup panel. The Warden's health plate shows its half-health phase change and which attack is charging. **In ring** or **Outside ring** reflects your position against that attack's real radius. Press **Space** to dash when offered, move out when it is unavailable, or time **G** just before impact to parry. **F7** restarts the no-save duel; **I** opens the Pack. Use **F10 → Combat effects → Reduced motion** to remove secondary smoke, sparks, and extra combat motion without hiding danger tells.

The Iron Warden art, furnace, floor, and warning effects also appear in the regular campaign. The dusk setup and no-save retry are specific to solo practice. This is one solo boss, not an expansion or outdoor boss takeover.

### Gear workshop

Extract the Windows archive and open **Combat-Workshop-Jade-Blade.cmd**, **Combat-Workshop-Mist-Fan.cmd**, or **Combat-Workshop-Stone-Staff.cmd**. The solo workshop starts at the gear panel. Use **1–4** to compare and **Enter** or the equip button to confirm. Fight the Iron Warden in the ember-lit court. **F7** resets the rehearsal so you can change gear and try again. Nothing here changes your campaign save. This is a separate rehearsal, not a wild boss or world event.

In the normal campaign, earn the Warden Seal before equipping the three relics. **Red Jade Edge** trades health for stronger basic strikes. **River Pearl Cord** trades strike damage for qi on a hit. **Ironbark Guard** trades art damage for extra health. Gear changes are blocked in combat; swapping cannot heal you.

**H** is **Reed Flash** for Jade Blade (lunge and spend a prepared combo for bonus damage), **Silk Reversal** for Mist Fan (strike along a lane and retreat), and **Mountain Vow** for Stone Staff (catch the next impact within the window and turn it into qi). **K** remains the first school art. School arts, qi, gear and damage are decided by the world simulation, not the HUD.

## Companion and ratings

Earn the Warden Seal in the regular campaign to call the **Lantern Fox** in Pack. Press **N** while wounded to request a heal; it has its own 14-second recovery. The fox now grows through combat XP. Previously earned fox levels migrate with old saves. Calling it and the character's best eligible Warden time are recorded in solo progress. You can try the fox immediately in the no-save workshop.

**Power** estimates your current loadout from real combat stats. It is not a leaderboard, purchase currency, or damage multiplier. A separate Warden medal grades the eligible solo clear time and does not advertise a loot-rate multiplier.

Try `Explore-Jade-Pass-Market.cmd` for a no-save start by the new stalls. Their counters and the parked wagon block movement; the trade road and bridge stay open. Cloth banners animate on Enhanced.

## Kingfisher Post

Talk to Mei at the courier post to take on **Dry Linen**. The flood left the town with one dry parcel. Give it to Keeper Ren for 8 silver and up to two trail tonics, or give it to Wen for 18 silver. The Journal (**L**) has both routes. Selecting a route only starts the walk; press **E** at the chosen recipient to finish the one-time handoff. The market launcher is a no-save rehearsal; in the normal campaign, the parcel and your decision are saved.

## Reed Crossing field event

Walk through Jade Pass to the west end of Reed Bridge and **speak to the relief crew**. One player can carry one bundle. The field event gives everyone in that world **45 seconds** to hand over **three bundles** at the east depot. **F4** walks toward the available stop; **E** actually takes or hands over a bundle.

- **Success:** the crew opens the two-way skiff south of the bridge for two minutes and Wen's tonics cost **5 silver**.
- **Failure:** the skiff stays closed during the one-minute shortage and tonics cost **11 silver**. The main bridge remains open.
- Between shifts, Wen charges the regular **8 silver**.

The field outcome affects the current world, including players who join during a shift. On a saved private host, a completed outcome survives restart only until its original expiry; unfinished carries are not saved. **Reed-Crossing-Rehearsal.cmd** is a local no-save way to try it. This event is separate from the Warden's solo trial and from character quests.

## Storm Antler

Press **F5** to find the roaming field guardian north of Reed Crossing. Follow its actual patrol, then press **E** within the displayed range if you want to take part. Nearby travelers who haven't joined aren't pulled into the encounter. Its charge threatens a strip, while its ring leaves a safe space near the center. A third strike can break a wind-up. The **Storm Pearl** is a first-clear reward for eligible contributors and adds 8 maximum HP. This is an outdoor encounter, not a solo timer or a supply event.

**Storm-Antler-Rehearsal.cmd** is a no-save shortcut to the highland. Normal encounters remain reachable by walking.

The action dock can be clicked or used with the labeled keys. Hover a skill to read its controls and live cooldown. The atlas and quest navigation remain available in compact windows. `See-Mist-Fan.cmd` and `See-Stone-Staff.cmd` open the gate preview with their own clothing and equipment; these previews do not change your solo save. Solo play pauses while a menu is open; the shared world does not. Solo story progress, experience, coins, tonics and seal equipment save automatically per name and school. Start with the same name and school and choose **Continue chapter**. You restart at the shrine with full health. A second local window can read a slot being played in the first but cannot overwrite it. Guest shared worlds do not save progress; invited private worlds keep host-owned slots.

Jade Blade specializes in close burst. Mist Fan has longer reach. Stone Staff has more health and can heal and guard with its school art. Players who damage the same foe and remain nearby get shared credit. The Warden’s amber sweep and red phase-two quake mark their actual impact areas. Move outside the ring or dodge before impact. The first Warden victory earns a seal worth +8 strike and art damage when equipped. Land three basic strikes in sequence for a finisher. Guard costs 12 qi, lasts 350 ms, and has a 1.5-second reuse delay. During its first 150 ms a parry negates the hit and restores 8 qi; a later block takes 40% damage. After the chapter, equip Vanguard for +4 damage or Wayfarer for +24 maximum health. Swaps are free near Elder Lin while out of combat. Practice loot never affects your regular solo save. Market stalls, walls and the river block both pursuit and direct attacks. Use the open gate, bridge and alleys.

## School mastery

After earning the Warden Seal and reaching level two, open **B** near Elder Lin while out of combat. The branches are alternatives, not a stack. **Precision** widens the perfect parry window. Jade gains stronger finishers, Mist gets stronger arts, and Stone recovers more qi on parry. **Flow** reduces art cost, with an extra discount for Mist, faster art reuse for Jade, and longer Iron Bell guard for Stone. Switch freely at Elder Lin or keep the old behavior by leaving mastery unchosen.

**Practice-School-Mastery.cmd** opens an eligible rehearsal character near the teacher without changing your saved campaign. Actual campaign choices are persisted.

## Moonwater Quay

Cross Reed Bridge and follow the new southern route to Moonwater Quay. **M** marks the harbor and guides you to Lian or the current waterfront objective. The exterior has a tea guild hall, warehouse, arcade, shrine terrace, customs storehouse, and riverside landing. Streets stay open; buildings have solid exteriors and no playable interiors in this build.

Speak to Harbormaster Lian, inspect the mooring ledger, and report back. The 24-silver errand reward is saved once in normal solo play. The harbor is a noncombat district. The extracted ZIP also has **Explore-Moonwater-Quay.cmd** and **View-Moonwater-Waterfront.cmd** for independent no-save previews. **Meet-Jade-Blade.cmd**, **Meet-Mist-Fan.cmd**, and **Meet-Stone-Staff.cmd** open no-save native galleries.

## Windglass Observatory

The reconstructed observatory is playable, not a render-only stage. In regular play, finish Elder Lin's oath, speak to Archivist Suyin, defeat the Sentinel, light the beacon, then return for Windglass Resonance. The Atlas walks you to a fighting distance instead of placing you directly under the Sentinel. Stone arcades use the same collision rules for the player, enemies, and camera.

- **Explore-Windglass-Observatory.cmd** starts the full chapter rehearsal at Suyin.
- **Fight-Windglass-Sentinel.cmd** jumps into the actual fight with Stone Staff. **F7** restarts the rehearsal. Neither preview saves progress.
- **View-Windglass-Cinematic.cmd** starts a windowed Jade Blade duel with the optional higher-resolution 3D pass. On a 1600×900 window the scene is rendered at 2000×1125, while the HUD stays at window resolution. It is opt-in and capped; it does not run on Low.

The original 1K sandstone and plaster maps are loaded on Enhanced; Low retains the matching 512² versions. Enhanced packs a second, tighter Windglass sun-depth projection into the original shadow texture and blends it into the wide one at the edges. The focused projection samples roughly 4.1 times as finely in world space along a linear dimension. It is baked with the terrain, not drawn a second time every frame. **F2** still compares Low and Enhanced. Source builds can use `--single-shadow` when diagnosing a graphics driver. Read the trajectory and boundary of the wind lane; sidestep it or time guard rather than relying on its color.

## Lantern Vault

Complete Windglass, then use the atlas to route to the Vault Tender. Speak to the tender, raise the bronze ward, and face the Vaultkeeper inside the northwest ruin. Its ground markers distinguish double-ended sweeps and crosses; step outside the shape, dodge, or time a perfect guard to expose the keeper. Eligible players who contribute can earn their own clear in the same private world. This is a shared encounter, not a private instance or a raid system.

Return to the tender for the **Ward Pendant**. Equip or remove it in **Pack** (**I**, then **P**) while out of combat. It reduces incoming telegraph damage by 20%, before rounding, but adds 2 qi to the cost of school arts. Your choice saves in solo. The archive's **Explore-Lantern-Vault.cmd** opens an eligible practice character with no save changes.

## Host from a Windows laptop

Playtest 0.45 uses protocol v22 with the same save schema. Update both client and private server together. Older solo saves retain their campaign, gear, companion and quest choices; make a backup before switching back to older builds. For temporary same-computer play, use `windows-x64/Host-Local.cmd`, choose **Shared world**, and connect at `127.0.0.1:4787`.

### Saved, invited private world

1. On Windows, run **Create-Invited-Local-Slot.cmd** once. It creates a test slot named Traveler under `%LOCALAPPDATA%\Lantern Vale\PrivateHost`.
2. Start **Host-Invited-Local.cmd**. At the game's title, choose **Saved co-op** (F6) and select `invites\traveler.json` from that host folder. The slot's name and school are assigned by the host.
3. Disconnect or restart the host and open the **same invitation** to resume the same slot. Only one connection can control a slot at a time. Keep the host directory across upgrades and back it up while the host is stopped.

For separate players, each needs a different slot. With the invited host stopped, configure each slot using the host's CLI, for example:

```powershell
.\vale-server.exe --host "$env:LOCALAPPDATA\Lantern Vale\PrivateHost" --create-slot mei --name Mei --school mist --listen 127.0.0.1:4787
```

For a trusted private overlay, substitute the laptop's actual private adapter IP for loopback when provisioning the invitation and binding the host. Use `--advertise IP:PORT` if the private address in the invitation needs to differ from the bind address. Invitations are secrets: share only the relevant export with each invited player over a private channel. Do not share the host's keys or ledger. The handshake verifies the invitation without sending the raw secret, but it does **not** encrypt the transport. Do not port-forward this server or use guest sessions as saved slots.

**Enter** opens the shared-world chat composer and sends the message; **Esc** cancels it. Chat is a short in-memory feed for the currently connected private realm, not a DM system. Any player in that realm can read a sent message. Do not send secrets or use the prototype chat over an untrusted network.

### Silk Gate Expedition

Silk Gate is a separate 2–4-player party instance. It is not a solo dungeon, an outdoor boss or the Reed Crossing event. It requires a saved, invited host. Join the same host using **different invitation files**, press **F9**, invite a player and have them accept. The leader can open the expedition once the group is out of combat and everyone else has selected Ready. The party's names, invites and expedition state are visible only to the relevant players; world chat is not available inside.

- Two different party members must hold the two lantern seals at the same time to open the gate. Then approach and fight the Custodian. Use **A** and **D** to take a seal, **E** to approach, **J** to strike, **Space** to dodge and **G** to parry. Watch for the wave and the focused slash, then punish the opening.
- A living participant who helps defeat the Custodian earns the **Silk Gate Sigil**, 60 XP and 30 silver once. The sigil is a loadout choice, not a permanent stat increase: **+7 damage to damaging school arts, −12 maximum HP**. Compare and equip it from **Pack** after returning. Durable rewards survive a host restart; parties and unfinished instances do not.
- To practice on one Windows PC, run **Host-Silk-Gate-Local.cmd**, leave it open, then run **Play-Silk-Gate-Local.cmd**. Two clients open with different slots in a separate loopback-only test room; use Alt+Tab to switch between Flint and Willow. This leaves your normal `PrivateHost` saves alone. Close both game windows and stop the host console when finished. Never share the test invitation files.

### Temporary guest world on a private overlay

For an unsaved guest session, configure your private overlay separately. On the laptop, open PowerShell in the extracted `windows-x64` folder:

```powershell
.\vale-server.exe --listen YOUR_PRIVATE_OVERLAY_IP:4787
```

Replace the placeholder with the laptop's real address on that private network. Each guest enters the address and port in the game's server field and chooses **Shared world**. Where a firewall rule is needed, restrict it to the private adapter or intended private peers, not the public profile. Keep the laptop awake and the server window open.

**Do not port-forward this build or bind it to a public-facing interface.** Invited slots authenticate and save progression. Guest connections are transient, and neither mode offers TLS, public moderation, or denial-of-service defenses. The game process does not create firewall or router rules and listens on loopback by default. The cap is 16 connections, not a tested capacity claim. WAN latency depends on the host and peers.

## Visual pass: Moonwater Quay and school galleries

Use **Explore-Moonwater-Quay.cmd** for the district approach or **View-Moonwater-Waterfront.cmd** for the piers. The rebuilt district keeps the original streets, ledger and quest. Enhanced adds crossing ripples and sky highlights to the river; Low keeps the same routes without the extra water work.

In a quiet area, press **C** or click the HUD portrait. **Outfit** frames the full character; **Face** moves the camera to eye level. **Q/F** orbits, the mouse wheel zooms, and **Esc** returns to play. The world remains live while you inspect. All three school galleries open in no-save previews. Source builds can start at the closer setting with `--moonwater --face-view --school mist`.

During combat, try the three **Combat-Workshop-*.cmd** launchers. **F10 → Combat effects → Reduced motion** removes secondary debris and dampens animation while preserving attack intent, timing, and enemy warning shapes. To override for one launch without changing your preference, pass `--quiet-effects`.

## Grounded materials and character art

The visual pass focuses on believable material and silhouette rather than a screen filter. At Jade Pass, the Kingfisher frontage uses irregular ashlar, recessed timber, one braced hanging sign, and folded textiles. Tailored player faces and worn villager clothing are native meshes and textures. The Iron Warden keeps its fight and readable attack shapes but uses more restrained iron armor and a grounded weapon silhouette.

Enhanced uses the actual licensed panorama colors, matte materials and weathered surface detail. Low keeps the new models and primary textures while skipping secondary rock/noise shading, the panorama, and the expensive lighting passes. Fog is still off by default. Use **Explore-Jade-Pass-Market.cmd**, a **Meet-*.cmd** gallery, or **Fight-Iron-Warden-*.cmd** to inspect the changes. This is a visual pass across selected scenes and assets, not a claim of photorealism everywhere.

## Jade Pass

The 0.26 starter district pass rebuilt playable Jade Pass. Its improvements carry over: masonry, timber, street edges, ceramic details and distant terrain were revised as geometry and materials, not pasted over the screen. The world uses warm daylight, cooler shadow bounce and local actor contact shadows. Enhanced adds richer surface lighting and edge smoothing at selected window sizes. Low keeps the updated geometry, skin and costume identity without the heavier shadow and smoothing passes. The HUD now uses native portraits of the actual school models.

Try **Explore-Jade-Pass-Market.cmd**. Use **F2** to compare Enhanced and Low, **V** for the lower field camera, and **C** for a close portrait. Fog is off by default on a fresh profile. If your driver shows an Enhanced edge artifact, use **Safe-Window.cmd** for a Low fallback or launch the client with `--no-edge-smooth`. `--matched-camera` retains the older effective lens for repeatable screenshot comparisons; it doesn't change gameplay or the save. This visual pass keeps 0.25's protocol 17 for private hosts.

## Display and recovery

The game starts with **distance fog off** on a fresh profile. Use **F10** to open Display or **F8** for Off / Light / Full. Use **F11** to toggle fullscreen. Display choices are saved on this computer. The game and UI adapt to window size; use the normal OS window controls to resize or maximize. Readability is best at 640×480 or larger. Press **F2** in Jade Pass to compare Enhanced and Low; use **F3** to see frame rate. At 720p or larger, Low renders 3D at 75% of the window dimensions while the HUD and menus stay at full resolution.

On Windows, root-level `Safe-Window.cmd` starts windowed with Low graphics and fog off, overriding your saved preferences. If neither launcher starts, run `Check-Windows-Package.cmd` to report system architecture and verify executable hashes. If you're trying fullscreen for the first time, start with the windowed build and toggle once you're in the game.

Optional: run `Measure-Jade-Pass-Low.cmd` to write `Market-Low-Frames.json` beside the launcher. The market preview closes by itself when it finishes sampling. It does not save character progress or connect to a server.

## Linux and macOS

- **Linux x64:** run `linux-x64/lantern-vale` after extracting (mark executable if necessary). It needs a working native display and OpenGL driver, and the packaged client links against the system ALSA audio library. The included Linux build was compiled against Debian 13; if your system has an older glibc, build locally from source.
- **macOS:** the portable Rust client is included as source, type-checked for Apple Silicon and Intel targets, with no macOS binary or native launch test in this archive. Build on your Mac using the commands below. This release does not supply Android or iOS clients.

## Build from source

In the extracted `source` folder (or the root of the standalone Source archive), with Rust/Cargo 1.94.1 and the OS's native development toolchain:

```sh
cargo build --locked --release
cargo test --locked --release
cargo run --locked --release --bin lantern-vale
cargo run --locked --release --no-default-features --bin vale-server
```

On Debian or Ubuntu, source builds need `libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev`. Linux sound uses PulseAudio (including PipeWire’s Pulse compatibility) or the default ALSA device. A desktop build workflow is supplied under `.github/workflows/desktop.yml` for use in your own repository. It is not evidence that an untested platform passed.

### Graphics and verification limits

The Enhanced preset uses longer sun shadows, a weathered material palette, a photographic cloud sky, and more detailed riverbanks and vegetation. The harbor has rough plaster and retaining-wall surfaces and timber skiffs with staggered strakes. The roof and lantern colors are muted, and cyan painted street lines are replaced by broken stone curb pieces. The river reflects sky color at glancing angles and animates narrow wakes and broken shoreline foam on Enhanced. Enhanced adds normal-mapped roof and paving relief, soft close contact shadows, and highlights. Low bypasses those detail samples and the sun shadow map, uses a smaller cloud texture and reduces scenery density, draw distance, character atlas size and effects. Both presets keep the textured world and animated characters. Jade Pass uses layered terrain beyond the playable boundary, curved roof edges, painted timber and window lattice. The default follow camera is closer and lower, and local nameplates no longer cover the player character. Characters use pose-specific lighting normals and each school has a different visual loadout. Jade Blade uses swept hair and articulated leather cuffs; Mist Fan has a layered scholar's mantle, and Stone Staff wears a fitted harness and layered plates. These new forms use the existing animated bodies. Raiders wear layered armor and cloth; Windglass Sentinel uses distinct plated geometry and a crystal lance over the existing animated base. Pine branches use a real needle cutout isolated from the original atlas, with authored tapered trunks and roots. Low uses fewer branches and reduced ornamental sections. Walk cadence now follows actual travel distance. Enhanced blends between idle and walk, interpolates strike and hit poses, and keeps close-up fabric detail. Low keeps discrete poses and the main gear silhouettes. These are visual changes only. This is a prototype; the main character animation, building silhouettes and distant scenery are not yet at the intended production quality. No minimum hardware or WAN capacity claim has been validated. A Windows executable cross-build is not a real Windows playtest.

See `DEVELOPMENT.md` for the verified prototype audit and remaining production milestones. See `CREDITS.md` for assets. No account, sign-in, downloader or runtime browser is required for this client. The character assets are bundled into the executable.
