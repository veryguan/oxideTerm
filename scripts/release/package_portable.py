#!/usr/bin/env python3
"""Build zero-install portable OxideTerm packages for Windows (x64) and macOS (arm64/x64)."""

from __future__ import annotations

import os
import plistlib
import shutil
import stat
import subprocess
import sys
import zipfile
from pathlib import Path

from conpty_runtime import stage_runtime as stage_conpty_runtime


ROOT_DIR = Path(__file__).resolve().parents[2]
RESOURCE_DIR = ROOT_DIR / "crates" / "oxideterm-gpui-app" / "resources"
MACOS_INFO_PLIST_EXTENSION_DIR = RESOURCE_DIR / "info"
MACOS_ENTITLEMENTS = RESOURCE_DIR / "OxideTerm.entitlements"
MACOS_DEPLOYMENT_TARGET = "13.0"
DIST_DIR = ROOT_DIR / "dist"
APP_NAME = "OxideTerm"
APP_IDENTIFIER = "com.oxideterm.app"
APP_PACKAGE = "oxideterm-gpui-app"
APP_BIN = "oxideterm-native"
CLI_PACKAGE = "oxideterm-cli"
CLI_BIN = "oxideterm"
CONNECTION_URI_SCHEMES = ("ssh", "telnet", "mosh", "rdp", "vnc", "spice")
AGENT_RESOURCE_DIR = "agents"
PORTABLE_MARKER_FILENAME = "portable"
PACKAGE_VERSION_FILENAME = "VERSION"
THIRD_PARTY_LICENSE_DIR = ROOT_DIR / "licenses" / "third-party"

RELEASE_DOCUMENTS = (
    (ROOT_DIR / "LICENSE", "LICENSE"),
    (RESOURCE_DIR / "backgrounds" / "LICENSE.md", "BACKGROUND-ASSETS-LICENSE.md"),
    (THIRD_PARTY_LICENSE_DIR / "GPUI-CE-LICENSE-APACHE", "GPUI-CE-LICENSE-APACHE"),
    (THIRD_PARTY_LICENSE_DIR / "MICROSOFT-TERMINAL-LICENSE-MIT", "MICROSOFT-TERMINAL-LICENSE-MIT"),
    (ROOT_DIR / "NOTICE", "NOTICE"),
    (THIRD_PARTY_LICENSE_DIR / "DISTRO-ICONS-NOTICE.md", "DISTRO-ICONS-NOTICE.md"),
    (THIRD_PARTY_LICENSE_DIR / "CC-BY-SA-3.0.txt", "CC-BY-SA-3.0.txt"),
    (THIRD_PARTY_LICENSE_DIR / "CC-BY-SA-4.0.txt", "CC-BY-SA-4.0.txt"),
    (THIRD_PARTY_LICENSE_DIR / "CC-BY-SA-2.5.txt", "CC-BY-SA-2.5.txt"),
    (THIRD_PARTY_LICENSE_DIR / "CC-BY-4.0.txt", "CC-BY-4.0.txt"),
    (THIRD_PARTY_LICENSE_DIR / "MATERIAL-ICON-THEME-LICENSE-MIT", "MATERIAL-ICON-THEME-LICENSE-MIT"),
    (ROOT_DIR / "README.md", "README.md"),
    (ROOT_DIR / "THIRD_PARTY_NOTICES.md", "THIRD_PARTY_NOTICES.md"),
    (ROOT_DIR / "agent" / "THIRD_PARTY_NOTICES.md", "AGENT_THIRD_PARTY_NOTICES.md"),
)


def run(command: list[str], *, cwd: Path = ROOT_DIR, env: dict[str, str] | None = None) -> None:
    print("+", " ".join(command), flush=True)
    subprocess.run(command, cwd=cwd, env=env, check=True)


def host_triple() -> str:
    output = subprocess.check_output(["rustc", "-vV"], text=True)
    for line in output.splitlines():
        if line.startswith("host:"):
            return line.split(":", 1)[1].strip()
    raise RuntimeError("rustc -vV did not report a host triple")


def workspace_version() -> str:
    in_workspace_package = False
    for line in (ROOT_DIR / "Cargo.toml").read_text(encoding="utf-8").splitlines():
        stripped = line.strip()
        if stripped == "[workspace.package]":
            in_workspace_package = True
            continue
        if in_workspace_package and stripped.startswith("["):
            break
        if in_workspace_package and stripped.startswith("version"):
            return stripped.split('"', 2)[1]
    raise RuntimeError("workspace.package version not found in Cargo.toml")


def display_version(semver_version: str) -> str:
    override = os.environ.get("OXIDETERM_DISPLAY_VERSION", "").strip()
    if override:
        if override.startswith("refs/tags/"):
            override = override[len("refs/tags/"):]
        return override
    return f"G-{semver_version}"


def target_label(triple: str) -> str:
    labels = {
        "x86_64-apple-darwin": "macos_x64",
        "aarch64-apple-darwin": "macos_arm64",
        "x86_64-pc-windows-msvc": "windows_x64",
        "aarch64-pc-windows-msvc": "windows_arm64",
    }
    return labels.get(triple, triple.replace("-", "_"))


def release_binary(target: str, target_was_explicit: bool, name: str) -> Path:
    binary_name = f"{name}.exe" if "windows" in target else name
    if target_was_explicit:
        return ROOT_DIR / "target" / target / "release" / binary_name
    return ROOT_DIR / "target" / "release" / binary_name


def make_executable(path: Path) -> None:
    if os.name == "nt":
        return
    mode = path.stat().st_mode
    path.chmod(mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)


def copy_tree(src: Path, dst: Path) -> None:
    if dst.exists():
        shutil.rmtree(dst)
    shutil.copytree(src, dst)


def copy_release_documents(dst: Path) -> None:
    dst.mkdir(parents=True, exist_ok=True)
    for source, destination_name in RELEASE_DOCUMENTS:
        if source.is_file():
            shutil.copy2(source, dst / destination_name)


def copy_icon_resources(dst: Path, target: str) -> None:
    src_root = RESOURCE_DIR / "icons"
    if not src_root.exists():
        raise FileNotFoundError(f"required resource directory not found: {src_root}")
    is_windows = "windows" in target

    variants_src = src_root / "variants"
    if variants_src.is_dir():
        variants_dst = dst / "variants"
        variants_dst.mkdir(parents=True, exist_ok=True)
        for item in sorted(variants_src.iterdir()):
            if not item.is_file():
                continue
            if item.suffix == ".png" or (is_windows and item.suffix == ".ico"):
                shutil.copy2(item, variants_dst / item.name)

    if is_windows:
        win_ico = src_root / "icon.ico"
        if win_ico.is_file():
            dst.mkdir(parents=True, exist_ok=True)
            shutil.copy2(win_ico, dst / win_ico.name)


def copy_runtime_resources(dst: Path, target: str) -> None:
    dst.mkdir(parents=True, exist_ok=True)
    agent_src = RESOURCE_DIR / AGENT_RESOURCE_DIR
    if agent_src.is_dir():
        copy_tree(agent_src, dst / AGENT_RESOURCE_DIR)
    copy_icon_resources(dst / "icons", target)

    cli_source = RESOURCE_DIR / "cli-bin" / target
    if not cli_source.exists():
        raise FileNotFoundError(f"target CLI resource directory not found: {cli_source}")
    copy_tree(cli_source, dst / "cli-bin" / target)

    if "windows" in target:
        stage_conpty_runtime(dst, target)


def cargo_build_env(target: str) -> dict[str, str]:
    env = os.environ.copy()
    if target.endswith("apple-darwin"):
        env["MACOSX_DEPLOYMENT_TARGET"] = MACOS_DEPLOYMENT_TARGET
        env["LIBGSSAPI_IMPL"] = "apple"
    return env


def build_release_binaries(target: str, target_was_explicit: bool) -> Path:
    args = [
        "cargo",
        "build",
        "--release",
        "-p",
        CLI_PACKAGE,
        "-p",
        APP_PACKAGE,
        "--bins",
    ]
    if target_was_explicit:
        args.extend(["--target", target])
    run(args, env=cargo_build_env(target))

    cli_source = release_binary(target, target_was_explicit, CLI_BIN)
    if not cli_source.exists():
        raise FileNotFoundError(f"CLI binary not found: {cli_source}")
    cli_out_dir = RESOURCE_DIR / "cli-bin" / target
    cli_out_dir.mkdir(parents=True, exist_ok=True)
    cli_dest = cli_out_dir / cli_source.name
    shutil.copy2(cli_source, cli_dest)
    make_executable(cli_dest)

    app_binary = release_binary(target, target_was_explicit, APP_BIN)
    if not app_binary.exists():
        raise FileNotFoundError(f"app binary not found: {app_binary}")
    return app_binary


def zip_directory(src: Path, dest: Path) -> None:
    if dest.exists():
        dest.unlink()
    with zipfile.ZipFile(dest, "w", compression=zipfile.ZIP_DEFLATED) as archive:
        for path in sorted(src.rglob("*")):
            arcname = path.relative_to(src.parent)
            info = zipfile.ZipInfo.from_file(path, arcname.as_posix())
            if path.is_dir():
                archive.writestr(info, b"")
                continue
            if os.name != "nt" and os.access(path, os.X_OK):
                info.external_attr = (0o100755 & 0xFFFF) << 16
            with path.open("rb") as file:
                archive.writestr(info, file.read())


def archive_windows_portable(package_root: Path, dest: Path) -> None:
    if dest.exists():
        dest.unlink()
    for name in ("7z", "7zz", "7za"):
        seven_zip = shutil.which(name)
        if seven_zip:
            run(
                [seven_zip, "a", "-tzip", "-mx=9", str(dest), package_root.name],
                cwd=package_root.parent,
            )
            return
    zip_directory(package_root, dest)


def read_macos_info_plist_extension(path: Path) -> dict:
    text = path.read_text(encoding="utf-8")
    try:
        loaded = plistlib.loads(text.encode("utf-8"))
    except plistlib.InvalidFileException:
        wrapped = (
            '<?xml version="1.0" encoding="UTF-8"?>'
            '<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" '
            '"https://www.apple.com/DTDs/PropertyList-1.0.dtd">'
            f'<plist version="1.0"><dict>{text}</dict></plist>'
        )
        loaded = plistlib.loads(wrapped.encode("utf-8"))
    if not isinstance(loaded, dict):
        raise RuntimeError(f"macOS Info.plist extension must be a dict: {path}")
    return loaded


def merge_plist_value(existing: object, incoming: object) -> object:
    if isinstance(existing, dict) and isinstance(incoming, dict):
        merged = dict(existing)
        merged.update(incoming)
        return merged
    return incoming


def build_macos_info_plist(semver_version: str, disp_version: str) -> dict:
    numeric_version = semver_version.partition("+")[0].partition("-")[0]
    plist = {
        "CFBundleDevelopmentRegion": "en",
        "CFBundleDisplayName": APP_NAME,
        "CFBundleExecutable": APP_BIN,
        "CFBundleIconFile": "icon.icns",
        "CFBundleIdentifier": APP_IDENTIFIER,
        "CFBundleInfoDictionaryVersion": "6.0",
        "CFBundleName": APP_NAME,
        "CFBundlePackageType": "APPL",
        "CFBundleShortVersionString": numeric_version,
        "CFBundleVersion": numeric_version,
        "OxideTermVersion": disp_version,
        "LSMinimumSystemVersion": MACOS_DEPLOYMENT_TARGET,
        "NSHighResolutionCapable": True,
        "CFBundleURLTypes": [
            {
                "CFBundleTypeRole": "Viewer",
                "CFBundleURLName": f"{APP_IDENTIFIER}.connection-uri",
                "CFBundleURLSchemes": list(CONNECTION_URI_SCHEMES),
            }
        ],
    }
    if MACOS_INFO_PLIST_EXTENSION_DIR.exists():
        for extension in sorted(MACOS_INFO_PLIST_EXTENSION_DIR.glob("*.plist")):
            for key, value in read_macos_info_plist_extension(extension).items():
                plist[key] = merge_plist_value(plist[key], value) if key in plist else value
    return plist


def is_macos_binary(path: Path) -> bool:
    if path.is_symlink() or not path.is_file():
        return False
    description = subprocess.check_output(
        ["file", "-b", str(path)], text=True, stderr=subprocess.DEVNULL
    )
    return "Mach-O" in description


def sign_macos_app_adhoc(app_dir: Path) -> None:
    contents = app_dir / "Contents"
    main_executable = contents / "MacOS" / APP_BIN
    for path in sorted(contents.rglob("*")):
        if path != main_executable and is_macos_binary(path):
            run(["codesign", "--force", "--sign", "-", str(path)])

    # Ad-hoc sign the bundle with entitlements so Apple Silicon can launch it directly.
    cmd = ["codesign", "--force", "--sign", "-"]
    if MACOS_ENTITLEMENTS.is_file():
        cmd.extend(["--entitlements", str(MACOS_ENTITLEMENTS)])
    cmd.append(str(app_dir))
    run(cmd)


def package_windows_portable(binary: Path, target: str, disp_version: str, label: str) -> Path:
    package_root = DIST_DIR / f"{APP_NAME}_{disp_version}_{label}_portable"
    if package_root.exists():
        shutil.rmtree(package_root)
    (package_root / "resources").mkdir(parents=True)

    shutil.copy2(binary, package_root / binary.name)
    copy_runtime_resources(package_root / "resources", target)
    copy_release_documents(package_root)
    (package_root / PACKAGE_VERSION_FILENAME).write_text(f"{disp_version}\n", encoding="utf-8")
    # Single-directory portable marker: all data and .ssh stay in this folder.
    (package_root / PORTABLE_MARKER_FILENAME).touch()

    archive_path = DIST_DIR / f"{package_root.name}.zip"
    archive_windows_portable(package_root, archive_path)
    shutil.rmtree(package_root)
    return archive_path


def package_macos_portable(
    binary: Path, target: str, semver_version: str, disp_version: str, label: str
) -> Path:
    package_root = DIST_DIR / f"{APP_NAME}_{disp_version}_{label}_portable"
    if package_root.exists():
        shutil.rmtree(package_root)
    package_root.mkdir(parents=True)

    app_dir = package_root / f"{APP_NAME}.app"
    contents = app_dir / "Contents"
    macos_dir = contents / "MacOS"
    resources_dir = contents / "Resources"
    macos_dir.mkdir(parents=True)
    resources_dir.mkdir(parents=True)

    app_binary = macos_dir / APP_BIN
    shutil.copy2(binary, app_binary)
    make_executable(app_binary)
    shutil.copy2(RESOURCE_DIR / "icons" / "icon.icns", resources_dir / "icon.icns")
    copy_runtime_resources(resources_dir, target)
    copy_release_documents(resources_dir / "licenses")
    (resources_dir / "licenses" / PACKAGE_VERSION_FILENAME).write_text(
        f"{disp_version}\n", encoding="utf-8"
    )

    plist = build_macos_info_plist(semver_version, disp_version)
    with (contents / "Info.plist").open("wb") as file:
        plistlib.dump(plist, file)

    sign_macos_app_adhoc(app_dir)

    # Place the portable marker right next to OxideTerm.app so double-clicking
    # the app runs immediately in single-directory portable mode with zero install.
    (package_root / PORTABLE_MARKER_FILENAME).touch()
    (package_root / PACKAGE_VERSION_FILENAME).write_text(f"{disp_version}\n", encoding="utf-8")
    copy_release_documents(package_root)

    archive_path = DIST_DIR / f"{package_root.name}.zip"
    if archive_path.exists():
        archive_path.unlink()
    run(
        ["ditto", "-c", "-k", "--keepParent", package_root.name, str(archive_path)],
        cwd=package_root.parent,
    )
    shutil.rmtree(package_root)
    return archive_path


def main() -> None:
    target_was_explicit = len(sys.argv) > 1 and sys.argv[1] != ""
    target = sys.argv[1] if target_was_explicit else host_triple()
    semver_version = workspace_version()
    disp_version = display_version(semver_version)
    label = target_label(target)

    os.environ.setdefault(
        "CLANG_MODULE_CACHE_PATH", str(ROOT_DIR / "target" / "clang-module-cache")
    )
    Path(os.environ["CLANG_MODULE_CACHE_PATH"]).mkdir(parents=True, exist_ok=True)

    if DIST_DIR.exists():
        shutil.rmtree(DIST_DIR)
    DIST_DIR.mkdir()

    print(f"==> Building portable {APP_NAME} {disp_version} for {target}", flush=True)
    app_binary = build_release_binaries(target, target_was_explicit)

    if "windows" in target:
        artifact = package_windows_portable(app_binary, target, disp_version, label)
    elif "apple-darwin" in target:
        artifact = package_macos_portable(app_binary, target, semver_version, disp_version, label)
    else:
        raise RuntimeError(f"unsupported portable target: {target}")

    print(f"==> Portable artifact ready: {artifact}", flush=True)


if __name__ == "__main__":
    main()
