# Lantern Vale quality gates

The long-term goal is an original native martial-arts MMO that players prefer to Silkroad/TLBB. A single benchmark, screenshot or self-assigned score cannot establish that.

| Area | Prototype evidence | Next evidence before a quality claim |
| --- | --- | --- |
| Combat | Two-phase boss, explicit wind-ups, target lock and same rules in local/shared worlds | Human tests of input buffering, hit feedback, animation blending and recovery on Windows; fair class comparison with several bosses |
| Progression | Tested solo save/restore and an equip reward | Durable shared-world character storage, reconnect, progression migrations, intentional economy and multiple rewards |
| New-player experience | A town quest, trade gate, responsive HUD, boss practice | Watch new players find the trainer, choose a school, finish a quest and join a friend without coaching |
| Graphics and frame time | Native 3D scene capture, lower-detail mode, fog off by default | Real-device p50/p95/p99 frame times at matched resolution/settings, Windows and macOS playtests, authored routes and varied architecture/animation |
| Multiplayer | Two real clients share state, 16-client loopback timing | Reconnect, round-trip play across different networks, server rollout/backup and security review before public exposure |

Do not use this milestone to infer minimum hardware, public server scale or comparative superiority. A meaningful comparative playtest should use the same devices, matched settings and representative sessions, and record both performance and player preference.

## Windows playtest before making a competitive claim

1. Run **Measure-Shrine-Low.cmd** and **Measure-Shrine-Cinematic.cmd** twice each with the same power mode, window size and background apps. Leave the keyboard and mouse alone during the stationary sample. The launchers skip both campaign saves and saved graphics overrides and write separate 240-frame JSON files next to the ZIP's launchers.
2. On the same device, start a fresh character without a guide. Record time to class choice, first damage dealt, first successful guard and Chapter I completion. Try one no-save rehearsal with each school before comparing readability.
3. On two physical clients, run the saved private host. Record round-trip latency, reconnect behavior after a network interruption, and save consistency after restarting the host. A local loopback pass is not evidence of public-player capacity.

Lower p95/p99 and fewer frames over 33.3 ms help local pacing; match resolution, preset, device and driver before comparing. Report the route separately from the standing sample. A smoother renderer cannot substitute for player retention or multiplayer operations testing.

## Opening chapter regression gate

- A fresh player can speak to Lin, clear each named captain, report back, fight the Warden, and turn in the quest. A duplicate or unrelated raider cannot satisfy a named captain. Reloading must keep the checklist, completion and chosen oath.
- In both graphics tiers, the market route must show the path without a wall filling the view; Lin's map must follow his hands; enemy wind-ups must stay readable even with Quiet Effects. If a participant reports that a step is unclear or the image still fails the target style, capture the exact position and do not self-grade the milestone as 10/10.
- Keep a matched native capture of the arrival and gate. Record which builds and settings produced it, and check a release binary through the named campaign launcher route. Authored meshes and motion are necessary improvements, not evidence of parity with a commercial MMO.

## Jade Pass art gate

- Compare two real builds at the market and chapter start, matching camera, fog, window size, preset and school. Compare the same character at portrait distance separately; the street view alone cannot establish face or rig quality.
- Judge at walking speed: a habitable building should read as an entrance, window, support, roof and actual human scale. A colored box, painted-on detail, or silhouette hidden by fog fails. Walk the market to the elder and toward the bridge; check that feet, stairs, visible obstacles and camera agree with simulation.
- Test the whole flow in a real client: read the current quest, approach and talk to the elder, open the atlas, switch graphics presets, and reopen the quest journal. Keep the main view visible with readable text at 1280×720, and check the compact layout separately.
- Log Low and Enhanced at the same spot with no background benchmarks. Start with repeated 1280×720 Low runs; target p95 at or below 33.3 ms on a named entry-level GPU, with no sustained spikes while crossing into the plaza. Verify with an actual Windows or Linux GPU before publishing a minimum spec.

For a reproducible standing market sample, run the client as shown below. The executable exits after 96 measured frame intervals. Repeat runs and record machine, driver, graphics preset, resolution, percentile spread and save state. This short stationary sample is a guard against renderer regressions, not a substitute for a long route or multiplayer load test.

```text
lantern-vale --market --windowed --size 1280x720 --low --fog off --frame-report market-low.json
```
