"""Host-side checks for Windows package entry points; not a Windows execution test."""
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile

from package_playtest import verify_archive, school_gallery_launchers, solo_boss_launchers, silk_local_launchers, windows_diagnostic, windows_launcher, write_source, windglass_launchers, sparring_launchers, reed_patrol_launchers, reed_contract_launchers


class WindowsEntryPointTests(unittest.TestCase):
    def test_portrait_studio_uses_live_no_save_class_previews(self):
        from package_playtest import portrait_studio_launchers
        scripts = portrait_studio_launchers()
        for title,school in (("Archer","archer"), ("Warrior","warrior"), ("Mage","magic")):
            text = scripts[f"Meet-The-{title}.cmd"]
            self.assertIn(f"--portrait-studio --school {school} --windowed", text)
            self.assertNotIn("--adventure", text)
            self.assertNotIn("--join", text)

    def test_adaptive_and_fixed_diagnostics_share_playable_route_and_resolution(self):
        from package_playtest import performance_launchers
        scripts = performance_launchers()
        for mode in ("Adaptive", "Fixed"):
            script = scripts[f"Measure-Graphics-{mode}.cmd"]
            self.assertIn("--shrine-tour --matched-camera --enhanced", script)
            self.assertIn("--size 1280x720 --fog off --report-frames 180", script)
            self.assertIn(f"Graphics-{mode}-Frames.json", script)
            self.assertNotIn("--join", script)
            self.assertEqual("--fixed-resolution" in script, mode == "Fixed")
        self.assertIn("--enhanced", scripts["Play-Smooth-Lantern-Vale.cmd"])
        self.assertIn("--low", scripts["Play-Lantern-Vale-Low.cmd"])

    def test_cold_kiln_has_separate_walkthrough_and_combat_rehearsals(self):
        from package_playtest import cold_kiln_launchers
        scripts = cold_kiln_launchers()
        self.assertIn("--cold-kiln --cinema", scripts["Explore-The-Cold-Kiln.cmd"])
        self.assertIn("--cold-kiln --low", scripts["Explore-The-Cold-Kiln-Low.cmd"])
        self.assertIn("--cold-kiln-fight --cinema", scripts["Fight-The-Cinder-Keeper.cmd"])
        for script in scripts.values():
            self.assertNotIn("--join", script)
            self.assertNotIn("--adventure", script)

    def test_bond_trial_launchers_keep_each_class_and_low_local(self):
        from package_playtest import bond_trial_launchers
        entries = bond_trial_launchers()
        for label, school, flag in (("Warrior", "warrior", "--cinema"),
                                    ("Archer", "archer", "--cinema"),
                                    ("Magic", "magic", "--cinema"),
                                    ("Low", "warrior", "--low")):
            s = entries[f"Try-Bond-Trial-{label}.cmd"]
            self.assertIn(f"--bond-trial --school {school} {flag}", s)
            self.assertNotIn("--adventure", s)
            self.assertNotIn("--join", s)

    def test_bell_court_launchers_open_the_same_local_area_at_two_presets(self):
        from package_playtest import bell_court_launchers
        scripts = bell_court_launchers()
        for name, flag in (("Cinematic", "--cinema"), ("Low", "--low")):
            script = scripts[f"Walk-Bell-Court-{name}.cmd"]
            self.assertIn(f"--shrine-tour {flag} --windowed", script)
            self.assertIn("--fog off", script)
            self.assertNotIn("--join", script)
            self.assertNotIn("--adventure", script)
        self.assertEqual(len(scripts), 2)

    def test_weathered_steel_launchers_open_all_three_no_save_classes(self):
        from package_playtest import weathered_steel_launchers
        scripts = weathered_steel_launchers()
        self.assertEqual(len(scripts), 3)
        for label, key in (("Warrior", "warrior"), ("Archer", "archer"), ("Magic", "magic")):
            contents = scripts[f"Try-Weathered-Steel-{label}.cmd"]
            self.assertIn(f"--sparring --school {key} --cinema --windowed", contents)
            for forbidden in ("--adventure", "--join", "--invite-file"):
                self.assertNotIn(forbidden, contents)

    def test_floodmarks_launcher_opens_the_isolated_survey(self):
        from package_playtest import floodmarks_launchers
        script = floodmarks_launchers()["Try-The-Floodmarks.cmd"]
        self.assertIn("--floodmarks --windowed --size 1280x800", script)
        for forbidden in ("--adventure", "--join", "--invite-file", "--waygate-tour"):
            self.assertNotIn(forbidden, script)

    def test_waygates_have_four_isolated_playable_launchers(self):
        from package_playtest import waygate_launchers
        scripts = waygate_launchers()
        for place, key in (("Jade-Pass", "jade"), ("Moonwater-Quay", "moonwater"),
                           ("Windglass", "windglass"), ("Lantern-Vault", "vault")):
            script = scripts[f"Try-Waygate-{place}.cmd"]
            self.assertIn(f"--waygate-tour {key} --windowed --size 1280x800", script)
            for forbidden in ("--adventure", "--join", "--invite-file"):
                self.assertNotIn(forbidden, script)
        self.assertEqual(len(scripts), 4)

    def test_warden_measure_launches_the_isolated_fight_in_each_preset(self):
        from package_playtest import warden_measure_launchers
        enhanced, low = warden_measure_launchers().values()
        for script in (enhanced, low):
            self.assertIn("--warden-measure", script)
            self.assertNotIn("--adventure", script)
            self.assertNotIn("--invite-file", script)
        self.assertIn("--cinema", enhanced)
        self.assertIn("--low", low)

    def test_shrine_tour_preview_never_opens_the_campaign_or_remote_host(self):
        from package_playtest import shrine_tour_launchers
        for name, script in shrine_tour_launchers().items():
            self.assertIn("--shrine-tour --windowed --size 1280x720 --fog off", script)
            self.assertIn("--low" if "Low" in name else "--cinema", script)
            self.assertNotIn("--adventure", script)
            self.assertNotIn("--frame-report", script)
            self.assertNotIn("--invite-file", script)

    def test_shrine_measurements_share_scene_but_write_separate_reports(self):
        from package_playtest import shrine_benchmark_launchers
        launchers = shrine_benchmark_launchers()
        self.assertEqual(set(launchers), {"Measure-Shrine-Low.cmd", "Measure-Shrine-Cinematic.cmd"})
        for preset, flag in (("Low", "--low"), ("Cinematic", "--cinema")):
            script = launchers[f"Measure-Shrine-{preset}.cmd"]
            self.assertIn("--shrine-tour --matched-camera --windowed --size 1280x720 --fog off", script)
            self.assertIn(f'{flag} --report-frames 240 --frame-report "%~dp0Shrine-{preset}-Frames.json"', script)
            self.assertNotIn("--invite-file", script)
            self.assertNotIn("--join", script)

    def test_riverlight_previews_use_the_same_no_save_scene_in_both_presets(self):
        from package_playtest import riverlight_launchers
        cinematic, low = riverlight_launchers().values()
        self.assertIn("--waterfront --matched-camera", cinematic)
        self.assertIn("--waterfront --matched-camera", low)
        self.assertIn("--cinema", cinematic)
        self.assertNotIn("--cinema", low)
        self.assertIn("--low", low)
        self.assertEqual(cinematic.replace("--cinema", "--low"), low)
        for launcher in (cinematic, low):
            for forbidden in ("--adventure", "--join", "--invite-file"):
                self.assertNotIn(forbidden, launcher)

    def test_silk_practice_stays_local_with_two_separate_invites(self):
        host, play = silk_local_launchers().values()
        self.assertIn("Silk Gate Practice", host)
        self.assertNotIn("PrivateHost", host)
        self.assertEqual(host.count("--listen 127.0.0.1:4794"), 3)
        for slot in ("flint", "willow"):
            self.assertIn(f"--create-slot {slot} ", host)
            self.assertIn(f'--invite-file "%VALE_SILK%\\invites\\{slot}.json"', play)
        self.assertEqual(play.count("--invite-file"), 2)
        self.assertNotIn("--join", play)
        self.assertNotIn("--create-slot", play)
        self.assertNotIn("\n", host.replace("\r\n", ""))
        self.assertNotIn("\n", play.replace("\r\n", ""))

    def test_ascension_and_lookout_launch_real_isolated_patrols(self):
        from package_playtest import ascension_launchers
        entries = ascension_launchers()
        self.assertIn("--ascension --low", entries["Try-Ascension-Caps-Low.cmd"])
        self.assertIn("--fox-patrol --cinema", entries["Walk-to-Silverpass-Lookout.cmd"])
        for script in entries.values():
            self.assertNotIn("--join", script)
            self.assertNotIn("--invite-file", script)
            self.assertNotIn("--adventure", script)

    def test_daybreak_tours_open_renderable_no_save_worlds(self):
        from package_playtest import daybreak_launchers
        entries = daybreak_launchers()
        for name, flags in {
            "Jade-Pass": "--market --cinema",
            "Moonwater": "--waterfront --cinema",
            "Highlands": "--wild --cinema",
            "Low": "--waterfront --low"
        }.items():
            script = entries[f"Visit-Daybreak-{name}.cmd"]
            self.assertIn(flags + " --windowed --size 1280x800 --fog off", script)
            self.assertNotIn("--adventure", script)
            self.assertNotIn("--join", script)
            self.assertNotIn("--invite-file", script)

    def test_fitting_room_starts_in_an_isolated_preview(self):
        from package_playtest import daybreak_launchers
        command = daybreak_launchers()["Try-Daybreak-Fittings.cmd"]
        self.assertIn('--fittings --school jade --cinema', command)
        self.assertNotIn("--adventure", command)
        self.assertNotIn("--join", command)
        self.assertNotIn("--invite-file", command)

    def test_storm_antler_launcher_is_not_the_dungeon(self):
        launch = windows_launcher("--wild", at_archive_root=True)
        self.assertIn('start "" /wait "%CD%\\lantern-vale.exe" --wild', launch)
        self.assertNotIn("--workshop", launch)
        self.assertNotIn("--join", launch)

    def test_storm_antler_low_is_the_same_isolated_rehearsal(self):
        from package_playtest import storm_launchers
        normal, low = storm_launchers().values()
        self.assertIn('--wild', normal)
        self.assertIn('--wild --low', low)
        self.assertTrue(all("--join" not in entry and "--adventure" not in entry for entry in (normal,low)))

    def test_fox_launchers_are_local_pet_rehearsals(self):
        from package_playtest import fox_launchers
        openings = fox_launchers()
        regular, low = openings["Try-Emberbond.cmd"], openings["Try-Emberbond-Low.cmd"]
        self.assertIn('--fox-patrol --school jade', regular)
        self.assertIn('--fox-patrol --school jade --low', low)
        self.assertIn('--fox-patrol --school jade --cinema', openings["Try-Silverpass.cmd"])
        self.assertIn('--fox-patrol --school jade --low --windowed', openings["Try-Silverpass-Low.cmd"])
        for launch in openings.values():
            self.assertNotIn('--adventure', launch)
            self.assertNotIn('--join', launch)
            self.assertNotIn('--invite-file', launch)

    def test_wolf_launcher_keeps_the_live_patrol_isolated(self):
        from package_playtest import fox_launchers
        entries = fox_launchers()
        for name in ("Try-Lantern-Wolf.cmd", "Try-Lantern-Wolf-Low.cmd"):
            launch = entries[name]
            self.assertIn("--wolf-patrol", launch)
            self.assertIn("--windowed", launch)
            self.assertNotIn("--adventure", launch)
            self.assertNotIn("--join", launch)

    def test_trial_launcher_opens_real_local_combat_with_clickable_classes(self):
        from package_playtest import sparring_launchers
        launch = sparring_launchers()["Try-Moonwater-Trials.cmd"]
        self.assertIn("--sparring --school warrior", launch)
        self.assertIn("--cinema", launch)
        self.assertNotIn("--capture", launch)
        self.assertNotIn("--join", launch)

    def test_wolf_walk_launcher_is_an_interactive_local_scene(self):
        from package_playtest import fox_launchers
        launch = fox_launchers()["Walk-with-the-Wolf.cmd"]
        self.assertIn("--wolf-walk", launch)
        self.assertIn("--cinema", launch)
        self.assertNotIn("--join", launch)
        self.assertNotIn("--capture", launch)

    def test_silverpass_measurement_is_a_local_fixed_resolution_run(self):
        from package_playtest import fox_launchers
        command = fox_launchers()["Measure-Silverpass-Low.cmd"]
        self.assertIn('--fox-patrol --low --windowed --size 1280x720 --fog off', command)
        self.assertIn('--frame-report "%~dp0Silverpass-Low-Frames.json"', command)
        self.assertNotIn("--adventure", command)
        self.assertNotIn("--join", command)

    def test_spoils_launchers_use_real_local_patrol_not_scored_contracts(self):
        from package_playtest import spoils_launchers
        regular, low = spoils_launchers().values()
        self.assertIn('--reed-raiders --school jade', regular)
        self.assertIn('--reed-raiders --school jade --low', low)
        for launch in (regular, low):
            self.assertNotIn('--adventure', launch)
            self.assertNotIn('--join', launch)
            self.assertNotIn('--reed-contract', launch)

    def test_vault_launchers_start_the_same_local_rehearsal(self):
        from package_playtest import vault_launchers
        normal, low = vault_launchers().values()
        self.assertIn('--vault', normal)
        self.assertIn('--vault --low', low)
        for launch in (normal, low):
            self.assertNotIn('--join', launch)
            self.assertNotIn('--adventure', launch)
            self.assertNotIn('--invite-file', launch)

    def test_notice_board_preview_does_not_simulate_a_company(self):
        command = windows_launcher("--company", at_archive_root=True)
        self.assertIn('lantern-vale.exe" --company', command)
        self.assertNotIn("--invite-file", command)
        self.assertNotIn("--connect", command)

    def test_exchange_launcher_is_an_offline_scene_preview(self):
        command = windows_launcher("--exchange", at_archive_root=True)
        self.assertIn('lantern-vale.exe" --exchange', command)
        self.assertNotIn("--invite-file", command)
        self.assertNotIn("--connect", command)

    def test_reedbank_launcher_starts_a_separate_no_save_world(self):
        command = windows_launcher("--works", at_archive_root=True)
        self.assertIn('lantern-vale.exe" --works', command)
        self.assertNotIn("--adventure", command)
        self.assertNotIn("--invite-file", command)

    def test_reed_crossing_launcher_stays_in_the_rehearsal(self):
        launch = windows_launcher("--crossing", at_archive_root=True)
        self.assertIn('start "" /wait "%CD%\\lantern-vale.exe" --crossing', launch)
        self.assertNotIn("--adventure", launch)
        self.assertNotIn("--join", launch)

    def test_school_workshops_open_the_read_only_rehearsal(self):
        for school in ("jade", "mist", "stone"):
            cmd = f"--workshop --school {school}"
            script = windows_launcher(cmd, at_archive_root=True)
            self.assertIn('pushd "%~dp0windows-x64"', script)
            self.assertIn(f'lantern-vale.exe" {cmd}', script)
            self.assertNotIn("--adventure", script)

    def test_reed_contract_launchers_start_local_tactical_challenges(self):
        scripts = reed_contract_launchers()
        self.assertEqual(set(scripts), {"Play-Reed-Contracts.cmd", "Play-Reed-Contracts-Low.cmd"})
        for content in scripts.values():
            self.assertIn('--reed-contract sweep', content)
            self.assertNotIn('--adventure', content)
            self.assertNotIn('--invite-file', content)
        self.assertIn('--low --windowed', scripts["Play-Reed-Contracts-Low.cmd"])

    def test_reed_patrol_opens_the_no_save_practice_start(self):
        scripts = reed_patrol_launchers()
        self.assertEqual(set(scripts), {"Fight-Reed-Patrol.cmd", "Fight-Reed-Patrol-Low.cmd"})
        for content in scripts.values():
            self.assertIn('--reed-raiders', content)
            self.assertNotIn('--adventure', content)
        self.assertIn('--low --windowed', scripts["Fight-Reed-Patrol-Low.cmd"])

    def test_sparring_is_an_isolated_native_launch_with_a_low_preset(self):
        scripts = sparring_launchers()
        expected = {"Moonwater-Sparring.cmd": "jade", "Moonwater-Sparring-Low.cmd": "jade",
                    "Practice-Mist-Fan.cmd": "mist", "Practice-Stone-Staff.cmd": "stone",
                    "Try-Moonwater-Trials.cmd": "warrior"}
        self.assertEqual(set(scripts), set(expected))
        for key, school in expected.items():
            content = scripts[key]
            self.assertIn(f'--sparring --school {school}', content)
            self.assertNotIn('--adventure', content)
        self.assertIn('--cinema', scripts["Moonwater-Sparring.cmd"])
        self.assertIn('--low --windowed', scripts["Moonwater-Sparring-Low.cmd"])

    def test_windglass_keeps_a_separate_explore_duel_and_cinematic_launch(self):
        scripts=windglass_launchers()
        self.assertIn('--observatory', scripts['Explore-Windglass-Observatory.cmd'])
        self.assertIn('--windglass-duel --school stone', scripts['Fight-Windglass-Sentinel.cmd'])
        self.assertIn('--windglass-duel --school jade --cinema', scripts['View-Windglass-Cinematic.cmd'])
        for launcher in scripts.values():
            self.assertNotIn('--invite-file', launcher)
            self.assertNotIn('--adventure', launcher)

    def test_direct_duels_start_separate_no_save_solo_runs(self):
        scripts = solo_boss_launchers()
        self.assertEqual(len(scripts), 3)
        for title, school in (("Jade-Blade", "jade"), ("Mist-Fan", "mist"), ("Stone-Staff", "stone")):
            launcher = scripts[f"Fight-Iron-Warden-{title}.cmd"]
            self.assertIn(f'lantern-vale.exe" --duel --school {school}', launcher)
            self.assertNotIn("--adventure", launcher)
            self.assertNotIn("--join", launcher)
            self.assertNotIn("--invite-file", launcher)

    def test_all_three_gallery_launchers_are_no_save_native_views(self):
        scripts = school_gallery_launchers()
        self.assertEqual(len(scripts), 3)
        for title, school in (("Jade-Blade", "jade"), ("Mist-Fan", "mist"), ("Stone-Staff", "stone")):
            launcher = scripts[f"Meet-{title}.cmd"]
            self.assertIn(f'lantern-vale.exe" --moonwater --portrait --school {school}', launcher)
            self.assertNotIn("--adventure", launcher)
            self.assertNotIn("--join", launcher)

    def test_guided_adventure_starts_saved_play_from_executable_directory(self):
        script = windows_launcher("--adventure", at_archive_root=True)
        self.assertIn('pushd "%~dp0windows-x64"', script)
        self.assertIn('start "" /wait "%CD%\\lantern-vale.exe" --adventure', script)
        self.assertIn('if not exist "lantern-vale.exe"', script)
        self.assertIn("Use Extract All", script)
        self.assertNotIn("--trial", script)
        self.assertNotIn("--gate", script)

    def test_named_chapter_profile_does_not_replace_normal_wanderer(self):
        from package_playtest import adventure_launchers
        launchers = adventure_launchers()
        self.assertIn('--adventure --name "Reed Traveler"', launchers["Start-Reed-Road-Chapter.cmd"])
        self.assertNotIn("--name", launchers["Guided-Adventure.cmd"])
        self.assertIn("--adventure --low", launchers["Guided-Adventure-Low.cmd"])
        self.assertTrue(all("--join" not in script for script in launchers.values()))

    def test_safe_window_is_available_at_both_locations(self):
        args = "--windowed --low --fog off"
        root = windows_launcher(args, at_archive_root=True)
        nested = windows_launcher(args, at_archive_root=False)
        self.assertIn('pushd "%~dp0windows-x64"', root)
        self.assertIn('pushd "%~dp0"', nested)
        for script in (root, nested):
            self.assertIn(args, script)
            self.assertNotIn("\n", script.replace("\r\n", ""))

    def test_market_rehearsal_uses_the_same_executable_as_guided_play(self):
        launch = windows_launcher("--market", at_archive_root=True)
        self.assertIn('pushd "%~dp0windows-x64"', launch)
        self.assertIn('lantern-vale.exe" --market', launch)
        self.assertNotIn("--adventure", launch)

    def test_diagnostic_checks_local_manifest_without_running_game(self):
        script = windows_diagnostic()
        self.assertIn("Get-Content -LiteralPath 'SHA256SUMS.txt'", script)
        self.assertIn("Get-FileHash -Algorithm SHA256 -LiteralPath", script)
        self.assertNotIn("ExecutionPolicy", script)
        self.assertNotIn("Start-Process", script)
        self.assertNotIn("Invoke-WebRequest", script)


class JadeGateLaunchers(unittest.TestCase):
    def test_exploration_launchers_keep_preview_and_graphics_separate(self):
        from package_playtest import jade_gate_launchers
        launchers = jade_gate_launchers()
        cinema = launchers["Explore-Jade-Gate.cmd"]
        low = launchers["Explore-Jade-Gate-Low.cmd"]
        for script in (cinema, low):
            self.assertIn("--gate --vista --windowed --size 1280x800 --fog off", script)
            self.assertNotIn("--adventure", script)
            self.assertNotIn("--join", script)
        self.assertIn("--cinema", cinema)
        self.assertIn("--low", low)


class SourceTests(unittest.TestCase):
    def test_split_archive_retains_project_layout_and_assets(self):
        with TemporaryDirectory() as d:
            root = Path(d)
            essentials = ("Cargo.toml", "Cargo.lock", ".gitignore", "rust-toolchain.toml",
                          "README.md", "src/game.rs", "assets/art.vam",
                          "vendor/macroquad/src/texture.rs", "vendor/macroquad/LICENSE-MIT")
            for name in essentials:
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(name.encode())
            release = root / "source.zip"
            with ZipFile(release, "w") as z:
                write_source(z, root, ("README.md",), prefix="")
            verify_archive(release)
            with ZipFile(release) as z:
                self.assertEqual(set(essentials), set(z.namelist()))
                self.assertEqual(b"assets/art.vam", z.read("assets/art.vam"))


if __name__ == "__main__":
    unittest.main()
