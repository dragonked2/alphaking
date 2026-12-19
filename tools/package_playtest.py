"""Package already-built Windows and Linux playtests without publishing them."""
from argparse import ArgumentParser
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
import re


UPLOAD_LIMIT = 20 * 1024 * 1024
SOURCE_PATTERNS = ("bench-v*.json", "frames-v*.json", "src/**/*",
                   "assets/**/*", "tests/**/*", "tools/**/*", ".github/**/*", "vendor/**/*")


def write_source(z, source, docs, prefix="source/"):
    for name in (*docs, ".gitignore", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml"):
        z.write(source / name, f"{prefix}{name}")
    for pattern in SOURCE_PATTERNS:
        for path in sorted(source.glob(pattern)):
            if path.is_file() and "__pycache__" not in path.parts:
                z.write(path, f"{prefix}{path.relative_to(source).as_posix()}")


def verify_archive(out):
    with ZipFile(out) as z:
        if z.testzip() is not None:
            raise ValueError(f"{out} failed ZIP integrity check")
    if out.stat().st_size >= UPLOAD_LIMIT:
        raise ValueError(f"{out} is above the attachment size limit")


def windows_launcher(arguments, *, at_archive_root):
    """A desktop launcher that reports extraction and process-start failures."""
    directory = r"%~dp0windows-x64" if at_archive_root else r"%~dp0"
    diagnostic = "Check-Windows-Package.cmd" if at_archive_root else r"..\Check-Windows-Package.cmd"
    return "\r\n".join((
        "@echo off",
        "setlocal EnableExtensions DisableDelayedExpansion",
        'set "VALE_ARCH=%PROCESSOR_ARCHITECTURE%"',
        'if defined PROCESSOR_ARCHITEW6432 set "VALE_ARCH=%PROCESSOR_ARCHITEW6432%"',
        'if /i "%VALE_ARCH%"=="x86" goto :unsupported',
        f'pushd "{directory}" 2>nul || goto :missing',
        'if not exist "lantern-vale.exe" goto :missing_exe',
        f'start "" /wait "%CD%\\lantern-vale.exe" {arguments}',
        'set "VALE_EXIT=%errorlevel%"',
        "popd",
        'if "%VALE_EXIT%"=="0" exit /b 0',
        "echo Lantern Vale could not start or ended with error %VALE_EXIT%.",
        f"echo Run {diagnostic} in the extracted folder to check the package.",
        "pause",
        "exit /b %VALE_EXIT%",
        ":missing_exe",
        "popd",
        ":missing",
        "echo Lantern Vale was not found. Use Extract All on the ZIP first.",
        "echo Keep this launcher with the rest of the extracted package.",
        "pause",
        "exit /b 2",
        ":unsupported",
        "echo This playtest is Windows x64. It cannot run on 32-bit Windows.",
        "pause",
        "exit /b 3",
        "",
    ))


def solo_boss_launchers():
    return {
        f"Fight-Iron-Warden-{label}.cmd": windows_launcher(
            f"--duel --school {school}", at_archive_root=True)
        for label, school in (
            ("Jade-Blade", "jade"), ("Mist-Fan", "mist"), ("Stone-Staff", "stone"))
    }


def ascension_launchers():
    return {
        "Visit-Silverpass-Lookout.cmd": windows_launcher(
            "--lookout-walk --windowed --size 1280x800", at_archive_root=True),
        "Visit-Silverpass-Lookout-Low.cmd": windows_launcher(
            "--lookout-walk --low --windowed --size 1024x640", at_archive_root=True),
        "Walk-to-Silverpass-Lookout.cmd": windows_launcher(
            "--fox-patrol --cinema --windowed --size 1280x800 --fog off", at_archive_root=True),
        "Try-Ascension-Caps-Low.cmd": windows_launcher(
            "--ascension --low --windowed --fog off", at_archive_root=True),
    }


def jade_gate_launchers():
    common = "--gate --vista --windowed --size 1280x800 --fog off"
    return {
        "Explore-Jade-Gate.cmd": windows_launcher(f"{common} --cinema", at_archive_root=True),
        "Explore-Jade-Gate-Low.cmd": windows_launcher(f"{common} --low", at_archive_root=True),
    }


def warden_measure_launchers():
    """An actual rematch rehearsal, deliberately isolated from rewards."""
    return {
        "Try-Wardens-Measure.cmd": windows_launcher(
            "--warden-measure --cinema --windowed --size 1280x720", at_archive_root=True),
        "Try-Wardens-Measure-Low.cmd": windows_launcher(
            "--warden-measure --low --windowed --size 1024x640", at_archive_root=True),
    }


def portrait_studio_launchers():
    return {
        f"Meet-The-{title}.cmd": windows_launcher(
            f"--portrait-studio --school {school} --windowed --size 1280x800",
            at_archive_root=True)
        for title,school in (("Archer","archer"), ("Warrior","warrior"), ("Mage","magic"))
    }


def performance_launchers():
    return {
        "Play-Smooth-Lantern-Vale.cmd": windows_launcher(
            "--enhanced --windowed --size 1280x720", at_archive_root=True),
        "Play-Lantern-Vale-Low.cmd": windows_launcher(
            "--low --windowed --size 1024x640", at_archive_root=True),
        **{
            f"Measure-Graphics-{label}.cmd": windows_launcher(
                f'--shrine-tour --matched-camera --enhanced {extra}--windowed --size 1280x720 '
                f'--fog off --report-frames 180 --frame-report "%~dp0Graphics-{label}-Frames.json"',
                at_archive_root=True)
            for label, extra in (("Adaptive", ""), ("Fixed", "--fixed-resolution "))
        },
    }


def cold_kiln_launchers():
    return {
        "Explore-The-Cold-Kiln.cmd": windows_launcher(
            "--cold-kiln --cinema --windowed --size 1280x800", at_archive_root=True),
        "Fight-The-Cinder-Keeper.cmd": windows_launcher(
            "--cold-kiln-fight --cinema --windowed --size 1280x800", at_archive_root=True),
        "Explore-The-Cold-Kiln-Low.cmd": windows_launcher(
            "--cold-kiln --low --windowed --size 1280x800", at_archive_root=True),
    }


def bond_trial_launchers():
    return {
        f"Try-Bond-Trial-{label}.cmd": windows_launcher(
            f"--bond-trial --school {school} {flags} --windowed --size 1280x800",
            at_archive_root=True)
        for label, school, flags in (("Warrior", "warrior", "--cinema"),
                                     ("Archer", "archer", "--cinema"),
                                     ("Magic", "magic", "--cinema"),
                                     ("Low", "warrior", "--low"))
    }


def bell_court_launchers():
    return {
        f"Walk-Bell-Court-{name}.cmd": windows_launcher(
            f"--shrine-tour {flag} --windowed --size 1280x800 --fog off",
            at_archive_root=True)
        for name, flag in (("Cinematic", "--cinema"), ("Low", "--low"))
    }


def shrine_tour_launchers():
    scene = "--shrine-tour --windowed --size 1280x720 --fog off"
    return {
        f"Explore-Western-Shrine-{preset}.cmd": windows_launcher(
            f"{scene} {flag}", at_archive_root=True)
        for preset, flag in (("Low", "--low"), ("Cinematic", "--cinema"))
    }


def shrine_benchmark_launchers():
    """The exact normal opener in a no-save diagnostic, not a replay."""
    scene = "--shrine-tour --matched-camera --windowed --size 1280x720 --fog off"
    return {
        f"Measure-Shrine-{preset}.cmd": windows_launcher(
            f'{scene} {flag} --report-frames 240 '
            f'--frame-report "%~dp0Shrine-{preset}-Frames.json"',
            at_archive_root=True)
        for preset, flag in (("Low", "--low"), ("Cinematic", "--cinema"))
    }


def riverlight_launchers():
    """Matched, no-save harbor previews with explicit quality overrides."""
    harbor = "--waterfront --matched-camera --windowed --size 1280x720 --fog off"
    return {
        "Explore-Riverlight-Cinematic.cmd": windows_launcher(
            f"{harbor} --cinema", at_archive_root=True),
        "Explore-Riverlight-Low.cmd": windows_launcher(
            f"{harbor} --low", at_archive_root=True),
    }


def daybreak_launchers():
    high = "--cinema --windowed --size 1280x800 --fog off"
    low = "--low --windowed --size 1280x800 --fog off"
    return {
        "Visit-Daybreak-Jade-Pass.cmd": windows_launcher(f"--market {high}", at_archive_root=True),
        "Visit-Daybreak-Moonwater.cmd": windows_launcher(f"--waterfront {high}", at_archive_root=True),
        "Visit-Daybreak-Highlands.cmd": windows_launcher(f"--wild {high}", at_archive_root=True),
        "Try-Daybreak-Fittings.cmd": windows_launcher(
            "--fittings --school jade --cinema --windowed --size 1280x800 --fog off", at_archive_root=True),
        "Visit-Daybreak-Low.cmd": windows_launcher(f"--waterfront {low}", at_archive_root=True),
    }


def windglass_launchers():
    return {
        "Explore-Windglass-Observatory.cmd": windows_launcher(
            "--observatory", at_archive_root=True),
        "Fight-Windglass-Sentinel.cmd": windows_launcher(
            "--windglass-duel --school stone", at_archive_root=True),
        "View-Windglass-Cinematic.cmd": windows_launcher(
            "--windglass-duel --school jade --cinema --windowed --size 1600x900",
            at_archive_root=True),
    }


def weathered_steel_launchers():
    return {
        f"Try-Weathered-Steel-{label}.cmd": windows_launcher(
            f"--sparring --school {school} --cinema --windowed --size 1280x800",
            at_archive_root=True)
        for label, school in (("Warrior", "warrior"), ("Archer", "archer"), ("Magic", "magic"))
    }


def sparring_launchers():
    return {
        "Try-Moonwater-Trials.cmd": windows_launcher(
            "--sparring --school warrior --cinema --windowed --size 1280x800",
            at_archive_root=True),
        "Moonwater-Sparring.cmd": windows_launcher(
            "--sparring --school jade --cinema", at_archive_root=True),
        "Moonwater-Sparring-Low.cmd": windows_launcher(
            "--sparring --school jade --low --windowed", at_archive_root=True),
        "Practice-Mist-Fan.cmd": windows_launcher(
            "--sparring --school mist --cinema", at_archive_root=True),
        "Practice-Stone-Staff.cmd": windows_launcher(
            "--sparring --school stone --cinema", at_archive_root=True),
    }


def reed_patrol_launchers():
    return {
        "Fight-Reed-Patrol.cmd": windows_launcher(
            "--reed-raiders --school jade --cinema", at_archive_root=True),
        "Fight-Reed-Patrol-Low.cmd": windows_launcher(
            "--reed-raiders --school jade --low --windowed", at_archive_root=True),
    }


def reed_contract_launchers():
    return {
        "Play-Reed-Contracts.cmd": windows_launcher(
            "--reed-contract sweep --school jade --cinema", at_archive_root=True),
        "Play-Reed-Contracts-Low.cmd": windows_launcher(
            "--reed-contract sweep --school jade --low --windowed", at_archive_root=True),
    }


def school_gallery_launchers():
    return {
        f"Meet-{label}.cmd": windows_launcher(
            f"--moonwater --portrait --school {school}", at_archive_root=True)
        for label, school in (
            ("Jade-Blade", "jade"), ("Mist-Fan", "mist"), ("Stone-Staff", "stone"))
    }


def spoils_launchers():
    return {
        "Try-Auto-Combat-and-Loot.cmd": windows_launcher(
            "--reed-raiders --school jade", at_archive_root=True),
        "Try-Auto-Combat-and-Loot-Low.cmd": windows_launcher(
            "--reed-raiders --school jade --low", at_archive_root=True),
    }


def fox_launchers():
    return {
        "Try-Silverpass.cmd": windows_launcher("--fox-patrol --school jade --cinema", at_archive_root=True),
        "Try-Silverpass-Low.cmd": windows_launcher("--fox-patrol --school jade --low --windowed", at_archive_root=True),
        "Measure-Silverpass-Low.cmd": windows_launcher(
            '--fox-patrol --low --windowed --size 1280x720 --fog off --frame-report "%~dp0Silverpass-Low-Frames.json"',
            at_archive_root=True),
        "Try-Emberbond.cmd": windows_launcher("--fox-patrol --school jade", at_archive_root=True),
        "Try-Emberbond-Low.cmd": windows_launcher("--fox-patrol --school jade --low", at_archive_root=True),
        "Walk-with-the-Wolf.cmd": windows_launcher(
            "--wolf-walk --cinema --windowed --size 1280x800", at_archive_root=True),
        "Try-Lantern-Wolf.cmd": windows_launcher(
            "--wolf-patrol --school jade --cinema --windowed --size 1280x800", at_archive_root=True),
        "Try-Lantern-Wolf-Low.cmd": windows_launcher(
            "--wolf-patrol --school jade --low --windowed --size 1024x640", at_archive_root=True),
    }


def storm_launchers():
    return {
        "Storm-Antler-Rehearsal.cmd": windows_launcher("--wild", at_archive_root=True),
        "Storm-Antler-Rehearsal-Low.cmd": windows_launcher("--wild --low", at_archive_root=True),
    }


def vault_launchers():
    return {
        "Enter-Lantern-Vault.cmd": windows_launcher("--vault", at_archive_root=True),
        "Enter-Lantern-Vault-Low.cmd": windows_launcher("--vault --low", at_archive_root=True),
    }


def floodmarks_launchers():
    return {"Try-The-Floodmarks.cmd": windows_launcher(
        "--floodmarks --windowed --size 1280x800", at_archive_root=True)}


def waygate_launchers():
    return {
        f"Try-Waygate-{place}.cmd": windows_launcher(
            f"--waygate-tour {key} --windowed --size 1280x800", at_archive_root=True)
        for place, key in (("Jade-Pass", "jade"), ("Moonwater-Quay", "moonwater"),
                           ("Windglass", "windglass"), ("Lantern-Vault", "vault"))
    }


def adventure_launchers():
    return {
        "Guided-Adventure.cmd": windows_launcher("--adventure", at_archive_root=True),
        "Guided-Adventure-Low.cmd": windows_launcher("--adventure --low", at_archive_root=True),
        "Start-Reed-Road-Chapter.cmd": windows_launcher(
            '--adventure --name "Reed Traveler"', at_archive_root=True),
    }


def windows_diagnostic():
    """Report package integrity locally; never run or modify an executable."""
    command = (
        "$ErrorActionPreference='Stop'; "
        "$rows=@(Get-Content -LiteralPath 'SHA256SUMS.txt'); "
        "if($rows.Count -ne 2){throw 'Expected two checksum entries.'}; "
        "$paths=@('windows-x64/lantern-vale.exe','windows-x64/vale-server.exe'); "
        "$failed=$false; "
        "foreach($p in $paths){"
        "$row=@($rows | Where-Object { $_ -match ('^[a-fA-F0-9]{64}  '+[regex]::Escape($p)+'$') }); "
        "if($row.Count -ne 1){throw ('Missing or invalid checksum for '+$p)}; "
        "if(!(Test-Path -LiteralPath $p -PathType Leaf)){ Write-Host ('MISSING: '+$p); $failed=$true; continue }; "
        "$actual=(Get-FileHash -Algorithm SHA256 -LiteralPath $p).Hash; "
        "if($actual -ieq $row[0].Substring(0,64)){Write-Host ('OK: '+$p)} "
        "else{Write-Host ('CHECKSUM MISMATCH: '+$p); $failed=$true} "
        "}; "
        "if($failed){exit 1}; "
        "Write-Host 'Both executables match the bundled checksums. This does not validate a digital signature.'"
    )
    return "\r\n".join((
        "@echo off",
        "setlocal EnableExtensions DisableDelayedExpansion",
        'pushd "%~dp0" 2>nul || goto :missing',
        'if not exist "SHA256SUMS.txt" goto :manifest',
        "echo Windows version:",
        "ver",
        'set "VALE_ARCH=%PROCESSOR_ARCHITECTURE%"',
        'if defined PROCESSOR_ARCHITEW6432 set "VALE_ARCH=%PROCESSOR_ARCHITEW6432%"',
        "echo System architecture: %VALE_ARCH%",
        'if /i "%VALE_ARCH%"=="x86" echo This Windows x64 build cannot run on 32-bit Windows.',
        'if /i "%VALE_ARCH%"=="ARM64" echo This x64 build requires Windows x64 app emulation on ARM.',
        'where powershell.exe >nul 2>nul || goto :no_powershell',
        f'powershell.exe -NoLogo -NoProfile -NonInteractive -Command "{command}"',
        'set "VALE_EXIT=%errorlevel%"',
        'if not "%VALE_EXIT%"=="0" echo Package check failed. Re-extract the complete ZIP and try again.',
        "popd",
        "pause",
        "exit /b %VALE_EXIT%",
        ":no_powershell",
        "echo PowerShell was not found. No checksum checks were performed.",
        "popd",
        "pause",
        "exit /b 4",
        ":manifest",
        "popd",
        ":missing",
        "echo The package manifest is missing. Use Extract All on the ZIP first.",
        "pause",
        "exit /b 2",
        "",
    ))



def silk_local_launchers():
    # A separate saved room for practising; never modify the player's existing
    # PrivateHost directory and never provision or listen beyond loopback.
    intro = (
        "@echo off",
        "setlocal EnableExtensions DisableDelayedExpansion",
        r'set "VALE_SILK=%LOCALAPPDATA%\Lantern Vale\Silk Gate Practice"',
        r'if not exist "%~dp0windows-x64\vale-server.exe" goto :missing',
        r'if not exist "%~dp0windows-x64\lantern-vale.exe" goto :missing',
    )
    host = (*intro, r'set "VALE_SERVER=%~dp0windows-x64\vale-server.exe"',
        r'if not exist "%VALE_SILK%\invites\flint.json" (',
        r'    "%VALE_SERVER%" --host "%VALE_SILK%" --listen 127.0.0.1:4794 --create-slot flint --name Flint --school jade',
        r'    if errorlevel 1 goto :failed',
        ')',
        r'if not exist "%VALE_SILK%\invites\willow.json" (',
        r'    "%VALE_SERVER%" --host "%VALE_SILK%" --listen 127.0.0.1:4794 --create-slot willow --name Willow --school mist',
        r'    if errorlevel 1 goto :failed',
        ')',
        'echo Keep this window open. When the server says it is listening, run Play-Silk-Gate-Local.cmd.',
        'echo This is a private rehearsal on this PC only.',
        r'"%VALE_SERVER%" --host "%VALE_SILK%" --listen 127.0.0.1:4794',
        'if errorlevel 1 goto :failed',
        'exit /b 0',
        ':failed',
        'echo The local practice room could not start. Check the message above. Do not delete existing save data.',
        'pause',
        'exit /b 1',
    )
    play = (*intro,
        r'if not exist "%VALE_SILK%\invites\flint.json" goto :setup',
        r'if not exist "%VALE_SILK%\invites\willow.json" goto :setup',
        r'pushd "%~dp0windows-x64" || goto :missing',
        r'start "Flint" "%CD%\lantern-vale.exe" --windowed --low --size 960x600 --invite-file "%VALE_SILK%\invites\flint.json"',
        r'start "Willow" "%CD%\lantern-vale.exe" --windowed --low --size 960x600 --invite-file "%VALE_SILK%\invites\willow.json"',
        'popd',
        'exit /b 0',
        ':setup',
        'echo Start Host-Silk-Gate-Local.cmd first and leave it running.',
        'pause',
        'exit /b 2',
    )
    end = (
        ':missing',
        'echo Use Extract All on the Windows ZIP and keep these launchers with the windows-x64 folder.',
        'pause',
        'exit /b 2',
        '',
    )
    return dict(zip(("Host-Silk-Gate-Local.cmd", "Play-Silk-Gate-Local.cmd"),
                    ("\r\n".join((*script, *end)) for script in (host, play))))



def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--windows-release", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--windows-only", action="store_true",
                        help="Write separate Windows and complete source archives; never consume or include a Linux binary.")
    args = parser.parse_args()
    source = Path(__file__).resolve().parents[1]
    version = re.search(r'^version = "0\.(\d+)\.\d+"',
                        (source / "Cargo.toml").read_text(), flags=re.M)[1]
    prefix = f"Lantern-Vale-v{int(version):02d}"
    docs = ("README.md", "QA.md", "CREDITS.md", "QUALITY-GATES.md", "DEVELOPMENT.md", "ART-DIRECTION.md")
    launchers = {
        "Preview-Windglass-Observatory": 'start "" lantern-vale.exe --observatory',
        "Explore-Jade-Pass-Market": 'start "" lantern-vale.exe --market',
        "Play-Jade-Pass": 'start "" lantern-vale.exe --gate --vista',
        "View-Jade-Pass-Low": 'start "" lantern-vale.exe --gate --vista --low',
        "See-Mist-Fan": 'start "" lantern-vale.exe --gate --vista --close --school mist',
        "See-Stone-Staff": 'start "" lantern-vale.exe --gate --vista --close --school stone',
        "Practice-Iron-Warden": 'start "" lantern-vale.exe --trial',
        "Host-Local": "vale-server.exe --listen 127.0.0.1:4787\r\npause",
    }
    args.output.mkdir(parents=True, exist_ok=True)
    modes = ((True, False),) if args.windows_only else ((True, False), (False, True), (False, False))
    for windows, include_source in modes:
        label = "Windows-x64" if windows else ("Source-and-Linux" if include_source else "Linux-x64")
        folder = "windows-x64" if windows else "linux-x64"
        release = args.windows_release if windows else source / "target/release"
        out = args.output / f"{prefix}-{label}.zip"
        with ZipFile(out, "w", ZIP_DEFLATED, compresslevel=7) as z:
            for doc in docs:
                z.write(source / doc, doc)
            digests = []
            for bin_name in ("lantern-vale", "vale-server"):
                name = bin_name + (".exe" if windows else "")
                path = release / name
                data = path.read_bytes()
                if windows:
                    pe = int.from_bytes(data[60:64], "little")
                    if data[:2] != b"MZ" or data[pe:pe + 6] != b"PE\0\0d\x86":
                        raise ValueError(f"{name} is not an x64 PE binary")
                elif data[:4] != b"\x7fELF" or not path.stat().st_mode & 0o111:
                    raise ValueError(f"{name} is not an executable ELF")
                z.write(path, f"{folder}/{name}")
                digests.append(f"{sha256(data).hexdigest()}  {folder}/{name}\n")
            z.writestr("SHA256SUMS.txt", "".join(digests))
            if windows:
                z.writestr("Play-Lantern-Vale.cmd", windows_launcher("--windowed --size 1024x640", at_archive_root=True))
                z.writestr(f"Start-{prefix}.cmd", windows_launcher("--windowed --size 1024x640", at_archive_root=True))
                z.writestr("Start-Cinematic-Lantern-Vale.cmd", windows_launcher(
                    "--cinema --windowed --size 1280x800", at_archive_root=True))
                if int(version) >= 77:
                    for name, launcher in portrait_studio_launchers().items():
                        z.writestr(name, launcher)
                if int(version) >= 76:
                    for name, launcher in performance_launchers().items():
                        z.writestr(name, launcher)
                if int(version) >= 74:
                    for name, launcher in cold_kiln_launchers().items():
                        z.writestr(name, launcher)
                if int(version) >= 73:
                    for name, launcher in bond_trial_launchers().items():
                        z.writestr(name, launcher)
                if int(version) >= 72:
                    for name, launcher in bell_court_launchers().items():
                        z.writestr(name, launcher)
                if int(version) >= 67:
                    for name, launcher in warden_measure_launchers().items():
                        z.writestr(name, launcher)
                    for name, launcher in shrine_tour_launchers().items():
                        z.writestr(name, launcher)
                    for name, launcher in shrine_benchmark_launchers().items():
                        z.writestr(name, launcher)
                if int(version) >= 66:
                    for name, launcher in riverlight_launchers().items():
                        z.writestr(name, launcher)
                if int(version) >= 63:
                    for name, launcher in jade_gate_launchers().items():
                        z.writestr(name, launcher)
                if int(version) >= 62:
                    z.writestr("Visit-Silverpass-Springs.cmd", windows_launcher(
                        "--lookout-walk --cinema --windowed --size 1280x800 --fog off", at_archive_root=True))
                z.writestr("Visit-Cloud-Terrace.cmd", windows_launcher(
                    "--lookout-walk --cinema --windowed --size 1280x800", at_archive_root=True))
                z.writestr("Enter-Bot-Court.cmd", windows_launcher("--bot-court 15 --windowed --size 1024x640", at_archive_root=True))

                for count in (10, 15, 20):
                    z.writestr(f"Practice-Bot-Court-{count}.cmd", windows_launcher(
                        f"--bot-court {count} --low --windowed --size 1024x640", at_archive_root=True))
                for count in (10, 15, 20):
                    z.writestr(f"Explore-Living-Road-{count}.cmd", windows_launcher(
                        f"--living-road {count} --low --windowed --size 1024x640", at_archive_root=True))
                for title, school in (("Jade", "jade"), ("Mist", "mist"), ("Stone", "stone")):
                    z.writestr(f"View-Silk-and-Timber-{title}.cmd", windows_launcher(
                        f"--gate --portrait --school {school} --matched-camera --cinema --windowed --size 1280x800 --fog off",
                        at_archive_root=True))
                for launcher, cmd in launchers.items():
                    z.writestr(f"{folder}/{launcher}.cmd", f'@echo off\r\ncd /d "%~dp0"\r\n{cmd}\r\n')
                for name, launcher in silk_local_launchers().items():
                    z.writestr(name, launcher)
                if int(version) >= 70:
                    for name, launcher in floodmarks_launchers().items():
                        z.writestr(name, launcher)
                for name, launcher in waygate_launchers().items():
                    z.writestr(name, launcher)
                for name, launcher in adventure_launchers().items():
                    z.writestr(name, launcher)
                for title, school in (("Jade-Blade", "jade"), ("Mist-Fan", "mist"), ("Stone-Staff", "stone")):
                    z.writestr(f"Combat-Workshop-{title}.cmd", windows_launcher(
                        f"--workshop --school {school}", at_archive_root=True))
                for name, launcher in solo_boss_launchers().items():
                    z.writestr(name, launcher)
                z.writestr("Explore-Jade-Pass-Market.cmd",
                           windows_launcher("--market", at_archive_root=True))
                z.writestr("Explore-Jade-Pass-Notice-Board.cmd",
                           windows_launcher("--company", at_archive_root=True))
                z.writestr("Explore-Jade-Pass-Exchange.cmd",
                           windows_launcher("--exchange", at_archive_root=True))
                z.writestr("Explore-Reedbank-Works.cmd",
                           windows_launcher("--works", at_archive_root=True))
                z.writestr("Reed-Crossing-Rehearsal.cmd",
                           windows_launcher("--crossing", at_archive_root=True))
                for name, launcher in fox_launchers().items():
                    z.writestr(name, launcher)
                for name, launcher in spoils_launchers().items():
                    z.writestr(name, launcher)
                for name, launcher in storm_launchers().items():
                    z.writestr(name, launcher)
                host_dir = r'%LOCALAPPDATA%\Lantern Vale\PrivateHost'
                for launcher, flags in (
                    ("Create-Invited-Local-Slot",
                     "--listen 127.0.0.1:4787 --create-slot traveler --name Traveler --school jade"),
                    ("Host-Invited-Local", "--listen 127.0.0.1:4787"),
                ):
                    z.writestr(f"{launcher}.cmd", "\r\n".join((
                        "@echo off",
                        "setlocal EnableExtensions DisableDelayedExpansion",
                        f'"%~dp0windows-x64\\vale-server.exe" --host "{host_dir}" {flags}',
                        "pause",
                        "",
                    )))
                z.writestr("Measure-Jade-Pass-Low.cmd", windows_launcher(
                    '--market --low --fog off --windowed --size 1280x720 '
                    '--frame-report "%~dp0Market-Low-Frames.json"', at_archive_root=True))
                for name, launcher in vault_launchers().items():
                    z.writestr(name, launcher)
                z.writestr("Explore-Lantern-Vault.cmd", windows_launcher("--vault", at_archive_root=True))
                z.writestr("Practice-School-Mastery.cmd", windows_launcher("--mastery-preview", at_archive_root=True))
                z.writestr("Explore-Moonwater-Quay.cmd", windows_launcher("--moonwater", at_archive_root=True))
                z.writestr("View-Moonwater-Waterfront.cmd", windows_launcher("--waterfront", at_archive_root=True))
                if int(version) >= 71:
                    for name, launcher in weathered_steel_launchers().items():
                        z.writestr(name, launcher)
                for name, launcher in sparring_launchers().items():
                    z.writestr(name, launcher)
                for name, launcher in reed_patrol_launchers().items():
                    z.writestr(name, launcher)
                for name, launcher in reed_contract_launchers().items():
                    z.writestr(name, launcher)
                for name, launcher in school_gallery_launchers().items():
                    z.writestr(name, launcher)
                z.writestr("Preview-Windglass-Observatory.cmd", windows_launcher("--observatory", at_archive_root=True))
                for name, launcher in ascension_launchers().items():
                    z.writestr(name, launcher)
                for name, launcher in daybreak_launchers().items():
                    z.writestr(name, launcher)
                for name, launcher in windglass_launchers().items():
                    z.writestr(name, launcher)
                safe = "--windowed --low --fog off"
                z.writestr("Safe-Window.cmd", windows_launcher(safe, at_archive_root=True))
                z.writestr(f"{folder}/Safe-Window.cmd",
                           windows_launcher(safe, at_archive_root=False))
                z.writestr("Check-Windows-Package.cmd", windows_diagnostic())
            elif include_source:
                write_source(z, source, docs)
        if include_source and out.stat().st_size >= UPLOAD_LIMIT:
            # Keep every asset and a reconstructible source tree. Splitting
            # copies is preferable to silently omitting files from the build.
            out.unlink()
            src_out = args.output / f"{prefix}-Source.zip"
            with ZipFile(src_out, "w", ZIP_DEFLATED, compresslevel=7) as z:
                write_source(z, source, docs, prefix="")
            verify_archive(src_out)
            print(src_out, src_out.stat().st_size)
            continue
        verify_archive(out)
        print(out, out.stat().st_size)
        if include_source:
            break

    if args.windows_only:
        src_out = args.output / f"{prefix}-Source.zip"
        with ZipFile(src_out, "w", ZIP_DEFLATED, compresslevel=7) as z:
            write_source(z, source, docs, prefix="")
        verify_archive(src_out)
        print(src_out, src_out.stat().st_size)


if __name__ == "__main__":
    main()
