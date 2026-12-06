#!/usr/bin/env python3
"""Offline regression tests for OpenWrt package architecture selection."""

import gzip
import io
import os
import re
import subprocess
import sys
import tarfile
import tempfile
import unittest
from pathlib import Path

from build_openwrt_pkg import ELF_TARGETS, _target_triple_family, validate_binary_arch

ROOT = Path(__file__).resolve().parents[1]
TARGETS = {
    "x86_64": (2, 1, 62),
    "i386_pentium4": (1, 1, 3),
    "aarch64": (2, 1, 183),
    "armv7": (1, 1, 40),
    "armv6": (1, 1, 40),
    "riscv64": (2, 1, 243),
    "mipsel": (1, 1, 8),
    "mips": (1, 2, 8),
}

TARGET_TRIPLES = {
    "x86_64": "x86_64-unknown-linux-musl",
    "i386_pentium4": "i686-unknown-linux-musl",
    "aarch64": "aarch64-unknown-linux-musl",
    "armv7": "armv7-unknown-linux-musleabihf",
    "armv6": "arm-unknown-linux-musleabi",
    "riscv64": "riscv64gc-unknown-linux-musl",
    "mipsel": "mipsel-unknown-linux-musl",
    "mips": "mips-unknown-linux-musl",
}


def _uleb(value):
    out = bytearray()
    while value >= 0x80:
        out.append((value & 0x7F) | 0x80)
        value >>= 7
    out.append(value)
    return bytes(out)


def _arm_attributes(cpu_arch, vfp_args, no_defaults=False, cpu_profile=None, fp_arch=None, simd_arch=None):
    attributes = _uleb(6) + _uleb(cpu_arch)
    if cpu_profile is not None:
        attributes += _uleb(7) + _uleb(cpu_profile)
    if fp_arch is not None:
        attributes += _uleb(10) + _uleb(fp_arch)
    if simd_arch is not None:
        attributes += _uleb(12) + _uleb(simd_arch)
    if vfp_args is not None:
        attributes += _uleb(28) + _uleb(vfp_args)
    if no_defaults:
        attributes += _uleb(64) + _uleb(0)
    file_scope = b"\x01" + (5 + len(attributes)).to_bytes(4, "little") + attributes
    vendor_payload = b"aeabi\0" + file_scope
    vendor = (4 + len(vendor_payload)).to_bytes(4, "little") + vendor_payload
    return b"A" + vendor


def elf_header(
    elf_class, endian, machine, *, arm_arch=None, vfp_args=0,
    arm_flags=None, include_arm_attributes=True, no_defaults=False, cpu_profile=None,
    fp_arch=None, simd_arch=None,
):
    """Build minimal ELF headers, including real ARM section/attribute tables."""
    raw = bytearray(52 if elf_class == 1 else 64)
    raw[:7] = b"\x7fELF" + bytes((elf_class, endian, 1))
    order = "little" if endian == 1 else "big"
    raw[16:18] = (2).to_bytes(2, order)
    raw[18:20] = machine.to_bytes(2, order)
    raw[20:24] = (1).to_bytes(4, order)
    if machine != 40:
        return bytes(raw)

    if elf_class != 1 or endian != 1:
        raise ValueError("ARM fixture expects ELF32 little-endian")
    flags = arm_flags if arm_flags is not None else 0x05000400
    raw[36:40] = flags.to_bytes(4, "little")
    shstrtab = b"\0.shstrtab\0.ARM.attributes\0"
    shstr_off = len(raw)
    if not include_arm_attributes:
        shoff = shstr_off + len(shstrtab)
        raw[32:36] = shoff.to_bytes(4, "little")
        raw[40:42] = (52).to_bytes(2, "little")
        raw[46:48] = (40).to_bytes(2, "little")
        raw[48:50] = (2).to_bytes(2, "little")
        raw[50:52] = (1).to_bytes(2, "little")
        null = bytes(40)
        shstr = b"".join(value.to_bytes(4, "little") for value in
                         (1, 3, 0, 0, shstr_off, len(shstrtab), 0, 0, 1, 0))
        return bytes(raw) + shstrtab + null + shstr

    if arm_arch is None:
        arm_arch = 10
    attrs = _arm_attributes(arm_arch, vfp_args, no_defaults, cpu_profile, fp_arch, simd_arch)
    attrs_off = shstr_off + len(shstrtab)
    shoff = attrs_off + len(attrs)
    raw[32:36] = shoff.to_bytes(4, "little")
    raw[40:42] = (52).to_bytes(2, "little")
    raw[46:48] = (40).to_bytes(2, "little")
    raw[48:50] = (3).to_bytes(2, "little")
    raw[50:52] = (1).to_bytes(2, "little")
    null = bytes(40)
    shstr = b"".join(value.to_bytes(4, "little") for value in
                     (1, 3, 0, 0, shstr_off, len(shstrtab), 0, 0, 1, 0))
    arm_attrs = b"".join(value.to_bytes(4, "little") for value in
                         (11, 0x70000003, 0, 0, attrs_off, len(attrs), 0, 0, 1, 0))
    return bytes(raw) + shstrtab + attrs + null + shstr + arm_attrs


def arm_fixture(target):
    if target == "armv7":
        return {
            "arm_arch": 10, "vfp_args": 1, "arm_flags": 0x05000400,
            "fp_arch": 4, "simd_arch": 0,
        }
    return {
        "arm_arch": 6, "vfp_args": 0, "arm_flags": 0x05000200,
        "fp_arch": 0, "simd_arch": 0,
    }


class OpenWrtPackageTest(unittest.TestCase):
    def test_build_edition_assets_preflight(self):
        # Exercise the actual build entrypoint without compiling or packaging.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "build.sh").write_bytes((ROOT / "build.sh").read_bytes())
            full, light = root / "full", root / "light"
            full.mkdir()
            for name in ("main.js", "tachyon.js", "server.js", "parental.js"):
                (full / name).write_text("fixture", encoding="utf-8")
            fake_bin = root / "bin"
            fake_bin.mkdir()
            cargo = fake_bin / "cargo"
            cargo.write_text("#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$CARGO_ARGS_LOG\"\nexit 42\n")
            cargo.chmod(0o755)
            log = root / "cargo-args"
            env = dict(os.environ, PATH=str(fake_bin) + os.pathsep + os.environ["PATH"],
                       CARGO_ARGS_LOG=str(log), SKIP_FE_BUILD="1", TACHYON_BUILD_STD="0",
                       TACHYON_CARGO_EXTRA_ARGS="", TACHYON_TARGETS="aarch64-unknown-linux-musl:aarch64",
                       TACHYON_EDITIONS="full light", TACHYON_FULL_VIEWS_DIR=str(full),
                       TACHYON_LIGHT_VIEWS_DIR=str(light))
            def run():
                return subprocess.run(["bash", str(root / "build.sh"), "2.0.0", str(root / "dist")],
                                      env=env, capture_output=True, text=True, check=False)

            result = run()
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("Missing light frontend assets", result.stderr)
            self.assertFalse(log.exists(), "must reject before starting Full compilation")

            light.mkdir()
            for name in ("main.js", "tachyon.js", "server.js"):
                (light / name).write_text("fixture", encoding="utf-8")
            result = run()
            self.assertIn("Light frontend contains Full-only views", result.stderr)
            self.assertFalse(log.exists())

            (light / "server.js").unlink()
            env["TACHYON_EDITIONS"] = "light"
            result = run()
            self.assertEqual(result.returncode, 42)
            args = log.read_text(encoding="utf-8").splitlines()
            self.assertIn("--locked", args)
            self.assertIn("--no-default-features", args)
            self.assertEqual(args[args.index("--features") + 1], "light")

            env["TACHYON_EDITIONS"] = "full"
            result = run()
            self.assertEqual(result.returncode, 42)
            args = log.read_text(encoding="utf-8").splitlines()
            self.assertIn("--locked", args)
            self.assertEqual(args[args.index("--features") + 1], "full")

            env["TACHYON_CARGO_EXTRA_ARGS"] = "--locked"
            result = run()
            self.assertEqual(result.returncode, 42)
            self.assertEqual(log.read_text(encoding="utf-8").splitlines().count("--locked"), 1)

    def test_all_build_script_targets_are_supported(self):
        build_script = (ROOT / "build.sh").read_text(encoding="utf-8")
        match = re.search(r'^ALL_TACHYON_TARGETS="([^"]+)"$', build_script, re.MULTILINE)
        self.assertIsNotNone(match, "build.sh must declare ALL_TACHYON_TARGETS")
        for pair in match.group(1).split():
            triple, arch = pair.split(":", 1)
            family = _target_triple_family(triple)
            fixture = arm_fixture(family) if family in ("armv6", "armv7") else {}
            with self.subTest(triple=triple, arch=arch):
                validate_binary_arch(elf_header(*ELF_TARGETS[family], **fixture), arch, triple)

    def test_target_matrix_with_rust_triples(self):
        for target, expected in TARGETS.items():
            triple = TARGET_TRIPLES[target]
            fixture = arm_fixture(target) if target in ("armv6", "armv7") else {}
            with self.subTest(target=target, triple=triple):
                validate_binary_arch(elf_header(*expected, **fixture), target, triple)

    def test_arm_eabi_float_abi_and_attributes_are_enforced(self):
        cases = [
            ("old EABI", "armv7", {"arm_arch": 10, "vfp_args": 1, "arm_flags": 0x04000400},
             "EABI version 5"),
            ("soft-float v7", "armv7", {"arm_arch": 10, "vfp_args": 1, "arm_flags": 0x05000200},
             "hard-float"),
            ("newer ISA", "armv7", {"arm_arch": 14, "vfp_args": 1, "arm_flags": 0x05000400},
             "exceeds armv7 target"),
            ("real-time profile", "armv7", {"arm_arch": 10, "vfp_args": 1, "arm_flags": 0x05000400,
                                           "cpu_profile": 82}, "CPU architecture profile"),
            ("VFPv4 on v7", "armv7", {"arm_arch": 10, "vfp_args": 1, "arm_flags": 0x05000400,
                                     "fp_arch": 5}, "exceeds VFPv3-D16"),
            ("NEON on v7", "armv7", {"arm_arch": 10, "vfp_args": 1, "arm_flags": 0x05000400,
                                     "simd_arch": 1}, "Advanced SIMD"),
            ("VFP on v6", "armv6", {"arm_arch": 6, "vfp_args": 0, "arm_flags": 0x05000200,
                                    "fp_arch": 2}, "cannot require VFP"),
            ("base PCS on hard-float", "armv7", {"arm_arch": 10, "vfp_args": 0, "arm_flags": 0x05000400},
             "VFP argument ABI"),
        ]
        for label, target, fixture, message in cases:
            with self.subTest(case=label), self.assertRaisesRegex(ValueError, message):
                validate_binary_arch(
                    elf_header(*TARGETS[target], **fixture),
                    target, TARGET_TRIPLES[target],
                )

        hard_float_v6 = elf_header(
            *TARGETS["armv6"], arm_arch=6, vfp_args=0, arm_flags=0x05000400,
        )
        with self.assertRaisesRegex(ValueError, "soft-float"):
            validate_binary_arch(hard_float_v6, "armv6", TARGET_TRIPLES["armv6"])

    def test_arm_attributes_are_required_and_validated(self):
        missing = elf_header(
            *TARGETS["armv7"], arm_arch=10, vfp_args=1,
            arm_flags=0x05000400, include_arm_attributes=False,
        )
        with self.assertRaisesRegex(ValueError, "missing .ARM.attributes"):
            validate_binary_arch(missing, "armv7", TARGET_TRIPLES["armv7"])

        undefined_vfp = elf_header(
            *TARGETS["armv6"], arm_arch=6, vfp_args=None, no_defaults=True,
            arm_flags=0x05000200,
        )
        with self.assertRaisesRegex(ValueError, "undefined"):
            validate_binary_arch(undefined_vfp, "armv6", TARGET_TRIPLES["armv6"])

        malformed = bytearray(elf_header(
            *TARGETS["armv7"], arm_arch=10, vfp_args=1, arm_flags=0x05000400,
        ))
        shstrtab = b"\0.shstrtab\0.ARM.attributes\0"
        malformed[52 + len(shstrtab)] = ord("X")
        with self.assertRaisesRegex(ValueError, "attributes format"):
            validate_binary_arch(bytes(malformed), "armv7", TARGET_TRIPLES["armv7"])

    def test_rejects_mismatched_binary_and_target_triple(self):
        payload = elf_header(*TARGETS["aarch64"])
        with self.assertRaisesRegex(ValueError, "ELF architecture"):
            validate_binary_arch(payload, "vendor-profile", "x86_64-unknown-linux-musl")

    def test_rejects_package_label_that_disagrees_with_build_target(self):
        payload = elf_header(*TARGETS["aarch64"])
        with self.assertRaisesRegex(ValueError, "does not match Rust target triple"):
            validate_binary_arch(payload, "x86_64", "aarch64-unknown-linux-musl")

    def test_custom_package_arch_requires_and_uses_target_triple(self):
        payload = elf_header(*TARGETS["aarch64"])
        validate_binary_arch(payload, "vendor-profile", "aarch64-unknown-linux-musl")
        with self.assertRaisesRegex(ValueError, "pass --target-triple"):
            validate_binary_arch(payload, "vendor-profile")
        with self.assertRaisesRegex(ValueError, "Unsupported Rust target triple"):
            validate_binary_arch(payload, "vendor-profile", "unknown-vendor-triple")

    def test_known_architecture_aliases_remain_supported_without_triple(self):
        payload = elf_header(*TARGETS["aarch64"])
        validate_binary_arch(payload, "aarch64_cortex-a53")
        with self.assertRaisesRegex(ValueError, "ELF architecture"):
            validate_binary_arch(payload, "arm_cortex-a9")

    def test_malformed_headers(self):
        good = elf_header(*TARGETS["aarch64"])
        variants = [
            b"", b"not ELF", good[:16], good[:63],
            good[:4] + b"\x03" + good[5:],  # class
            good[:5] + b"\x00" + good[6:],  # encoding
            good[:6] + b"\x00" + good[7:],  # identification version
            good[:16] + b"\x01\x00" + good[18:],  # relocatable object
            good[:20] + b"\x00" * 4 + good[24:],  # ELF version
        ]
        for raw in variants:
            with self.subTest(raw=raw.hex()), self.assertRaises(ValueError):
                validate_binary_arch(raw, "aarch64")

    def test_build_rejects_reused_release_output(self):
        # Exercise the entrypoint with no real compiler or package installation.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "build.sh").write_bytes((ROOT / "build.sh").read_bytes())
            bin_dir = root / "bin"
            bin_dir.mkdir()
            cargo = bin_dir / "cargo"
            cargo.write_text('#!/bin/sh\nprintf called > "$CARGO_LOG"\nexit 42\n')
            cargo.chmod(0o755)
            log = root / "cargo-log"
            output = root / "output"
            output.mkdir()
            full = root / "full"
            full.mkdir()
            for name in ("main.js", "tachyon.js"):
                (full / name).write_text("fixture")
            env = dict(os.environ, PATH=str(bin_dir) + os.pathsep + os.environ["PATH"],
                       CARGO_LOG=str(log), SKIP_FE_BUILD="1", TACHYON_BUILD_STD="0",
                       TACHYON_CARGO_EXTRA_ARGS="", TACHYON_EDITIONS="full",
                       TACHYON_TARGETS="aarch64-unknown-linux-musl:aarch64",
                       TACHYON_FULL_VIEWS_DIR=str(full))

            def run():
                return subprocess.run(
                    ["bash", root / "build.sh", "2.0.0-ci", output],
                    env=env, capture_output=True, text=True, timeout=30,
                )

            for name in ("tachyon-aarch64-v1.9.9.apk",
                         "tachyon-aarch64-v2.0.0-ci.ipk",
                         "tachyon-entware-aarch64-v1.9.9.tar.gz",
                         "SHA256SUMS", "install.sh", "uninstall.sh"):
                with self.subTest(name=name):
                    stale = output / name
                    stale.write_bytes(b"old artifact")
                    result = run()
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn("choose a fresh output directory", result.stderr)
                    self.assertFalse(log.exists())
                    self.assertEqual(stale.read_bytes(), b"old artifact")
                    stale.unlink()

            dangling = output / "tachyon-old.apk"
            dangling.symlink_to(output / "absent")
            result = run()
            self.assertIn("choose a fresh output directory", result.stderr)
            self.assertFalse(log.exists())
            self.assertTrue(dangling.is_symlink())
            dangling.unlink()

            unrelated = output / "notes.txt"
            unrelated.write_text("keep")
            result = run()
            self.assertEqual(result.returncode, 42, result.stderr)
            self.assertEqual(log.read_text(), "called")
            self.assertEqual(unrelated.read_text(), "keep")

    def test_installer_verified_transport(self):
        source = (ROOT / "install.sh").read_text(encoding="utf-8")
        match = re.search(r"^download_file_once\(\) \{\n.*?^\}", source,
                          re.MULTILINE | re.DOTALL)
        self.assertIsNotNone(match)
        script = match.group() + r'''
_wget_supports_ipv4() { [ "$IPV4" = 1 ]; }
_resolve_effective_proxy() { :; }
_curl_is_network_retryable_rc() { return 1; }
wget() {
    printf '%s\n' "$*" >> "$TRACE"
    # Simulate certificate failure; no traffic or real downloads.
    return 1
}
curl() {
    printf '%s\n' "$*" >> "$TRACE"
    return 60
}
download_file_once "$URL" "$DEST" "$POLICY"
'''
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            trace, dest = directory / "trace", directory / "dest"
            cases = (
                ("wget", "strict", "1", "https://example.invalid/a", 2),
                ("wget", "strict", "0", "https://example.invalid/a", 2),
                ("wget", "legacy", "1", "https://example.invalid/a", 2),
                ("wget", "legacy", "0", "https://example.invalid/a", 2),
                ("wget", "strict", "1", "http://example.invalid/a", 0),
                ("curl", "strict", "0", "https://example.invalid/a", 1),
                ("curl", "legacy", "0", "https://example.invalid/a", 1),
                ("curl", "strict", "0", "http://example.invalid/a", 0),
            )
            for fetcher, policy, ipv4, url, count in cases:
                with self.subTest(fetcher=fetcher, policy=policy, ipv4=ipv4, url=url):
                    trace.write_text("")
                    env = dict(os.environ, FETCHER=fetcher, POLICY=policy,
                               IPV4=ipv4, URL=url, DEST=str(dest), TRACE=str(trace),
                               INSTALLER_USER_AGENT="test", CONNECT_TIMEOUT="15",
                               DOWNLOAD_TIMEOUT="60")
                    result = subprocess.run(["sh", "-c", script], env=env,
                                            capture_output=True, text=True, timeout=10)
                    self.assertNotEqual(result.returncode, 0)
                    calls = trace.read_text().splitlines()
                    self.assertEqual(len(calls), count, result.stderr)
                    if fetcher == "wget" and count:
                        self.assertEqual("--no-check-certificate" in calls[-1],
                                         policy == "legacy")
                        self.assertEqual("-4" in calls[-1].split(), ipv4 == "1")
                    if fetcher == "curl" and count:
                        self.assertEqual("--proto =https --proto-redir =https" in calls[0],
                                         policy == "strict")
                    self.assertFalse(dest.exists())

    def test_installer_requires_orchestrator_checksum(self):
        # Source only the exact installer functions; no router or network access.
        import hashlib
        import shutil

        source = (ROOT / "install.sh").read_text(encoding="utf-8")
        functions = []
        for name in ("verify_sha256_file", "verify_bundle_checksum",
                     "download_tachyon_package"):
            match = re.search(r"^" + name + r"\(\) \{\n.*?^\}", source,
                              re.MULTILINE | re.DOTALL)
            self.assertIsNotNone(match, name)
            functions.append(match.group())
        self.assertIsNotNone(shutil.which("sha256sum"))
        script = "\n".join(functions) + r'''
command_exists() {
    [ "$MISSING_TOOL" != 1 ] && command -v "$1" >/dev/null 2>&1
}
warn() { printf '%s\n' "$*" >&2; }
err() { printf '%s\n' "$*" >&2; }
ok() { :; }
download_file() {
    case "$1" in
        package)
            [ "$4:$5" = pkg:strict ] && cp "$FIXTURE" "$2" ;;
        sums)
            [ "$4:$5" = sha256:strict ] && [ "$MISSING_SUMS" != 1 ] && cp "$MANIFEST" "$2" ;;
        *) return 1 ;;
    esac
}
download_tachyon_package tachyon-test.apk package sums v2.0.0 apk
'''
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            fixture = directory / "fixture"
            fixture.write_bytes(b"synthetic package, never installed")
            manifest = directory / "manifest"
            digest = hashlib.sha256(fixture.read_bytes()).hexdigest()
            cases = (
                ("valid", digest + "  tachyon-test.apk\n", "0", "0", True),
                ("missing manifest", "", "1", "0", False),
                ("missing tool", digest + "  tachyon-test.apk\n", "0", "1", False),
                ("wrong digest", "0" * 64 + "  tachyon-test.apk\n", "0", "0", False),
                ("missing entry", digest + "  other.apk\n", "0", "0", False),
            )
            for index, (name, content, no_sums, no_tool, expected) in enumerate(cases):
                with self.subTest(case=name):
                    scratch = directory / str(index)
                    scratch.mkdir()
                    manifest.write_text(content, encoding="utf-8")
                    env = dict(os.environ, TMP_DIR=str(scratch), FIXTURE=str(fixture),
                               MANIFEST=str(manifest), MISSING_TOOL=no_tool,
                               MISSING_SUMS=no_sums)
                    result = subprocess.run(["sh", "-c", script], env=env,
                                            capture_output=True, text=True, timeout=10)
                    self.assertEqual(result.returncode == 0, expected, result.stderr)

    def test_package_cli(self):
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            payload = elf_header(*TARGETS["aarch64"]) + b"fixture-only"
            binary = directory / "tachyon"
            binary.write_bytes(payload)
            views = directory / "views"
            views.mkdir()
            ipk, apk = directory / "test.ipk", directory / "test.apk"

            def run(arch, target_triple, epoch="1700000000"):
                return subprocess.run(
                    [
                        sys.executable, ROOT / "tools/build_openwrt_pkg.py",
                        "--bin", binary, "--arch", arch,
                        "--target-triple", target_triple,
                        "--version", "2.0.0-test",
                        "--views-dir", views, "--out-ipk", ipk, "--out-apk", apk,
                    ],
                    cwd=ROOT,
                    env={**os.environ, "SOURCE_DATE_EPOCH": epoch},
                    capture_output=True, text=True, timeout=30,
                )

            bad = run("x86_64", "aarch64-unknown-linux-musl")
            self.assertNotEqual(bad.returncode, 0)
            self.assertIn("does not match Rust target triple", bad.stderr)
            self.assertFalse(ipk.exists())
            self.assertFalse(apk.exists())

            good = run("aarch64", "aarch64-unknown-linux-musl")
            self.assertEqual(good.returncode, 0, good.stderr)

            # Fixed source epoch, not filesystem timestamps, owns metadata.
            first_ipk, first_apk = ipk.read_bytes(), apk.read_bytes()
            os.utime(binary, (1700000123, 1700000123))
            again = run("aarch64", "aarch64-unknown-linux-musl")
            self.assertEqual(again.returncode, 0, again.stderr)
            self.assertEqual(ipk.read_bytes(), first_ipk)
            self.assertEqual(apk.read_bytes(), first_apk)

            later = run("aarch64", "aarch64-unknown-linux-musl", "1700000001")
            self.assertEqual(later.returncode, 0, later.stderr)
            self.assertNotEqual(ipk.read_bytes(), first_ipk)
            self.assertNotEqual(apk.read_bytes(), first_apk)
            with tarfile.open(fileobj=io.BytesIO(gzip.decompress(apk.read_bytes())),
                              mode="r:", ignore_zeros=True) as archive:
                pkginfo = archive.extractfile(".PKGINFO").read().decode()
                self.assertIn("builddate = 1700000001\n", pkginfo)

            # Restore the original epoch for the existing package contract checks.
            restored = run("aarch64", "aarch64-unknown-linux-musl")
            self.assertEqual(restored.returncode, 0, restored.stderr)
            self.assertEqual(ipk.read_bytes(), first_ipk)
            self.assertEqual(apk.read_bytes(), first_apk)

            expected_keep = (
                "/etc/tachyon/\n"
                "/etc/tachyon-core/\n"
                "/usr/bin/tachyon-core\n"
                "/etc/tachyon-local-ui/\n"
                "/etc/tachyon-local-release/\n"
                "/etc/apk/commit_hooks.d/95-tachyon-local-ui\n"
                "/opt/torrserver/\n"
                "/opt/torrserver-silo/\n"
            )

            def assert_payload(archive, prefix):
                self.assertEqual(
                    archive.extractfile(prefix + "usr/bin/tachyon").read(), payload
                )
                keep = archive.extractfile(
                    prefix + "lib/upgrade/keep.d/tachyon"
                ).read().decode()
                self.assertEqual(keep, expected_keep)
                self.assertFalse(
                    any("torrserver" in member.name.lower() for member in archive.getmembers())
                )

            with tarfile.open(ipk, "r:gz") as outer:
                data = outer.extractfile("./data.tar.gz").read()
                control = outer.extractfile("./control.tar.gz").read()
            with tarfile.open(fileobj=io.BytesIO(control), mode="r:gz") as control_archive:
                control_text = control_archive.extractfile("./control").read().decode()
            self.assertIn("Architecture: aarch64\n", control_text)
            with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as archive:
                assert_payload(archive, "./")
            with tarfile.open(fileobj=io.BytesIO(gzip.decompress(apk.read_bytes())),
                              mode="r:", ignore_zeros=True) as archive:
                pkginfo = archive.extractfile(".PKGINFO").read().decode()
                self.assertIn("arch = aarch64\n", pkginfo)
                self.assertIn("builddate = 1700000000\n", pkginfo)
                assert_payload(archive, "")


if __name__ == "__main__":
    unittest.main()
