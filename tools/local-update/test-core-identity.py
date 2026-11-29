#!/usr/bin/env python3
import copy
import hashlib
import importlib.util
import io
import tarfile
import unittest
from pathlib import Path
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('core_identity', Path(__file__).with_name('core-identity.py'))
core = importlib.util.module_from_spec(spec)
spec.loader.exec_module(core)


def archive(machine=183, duplicate=False, link=False, name='./tachyon-core-aarch64-v1.2.3'):
    blob = io.BytesIO()
    binary = bytearray(64)
    binary[:6] = b'\x7fELF\x02\x01'
    binary[18:20] = machine.to_bytes(2, 'little')
    with tarfile.open(fileobj=blob, mode='w:gz') as tar:
        for _ in range(2 if duplicate else 1):
            info = tarfile.TarInfo(name)
            if link:
                info.type = tarfile.SYMTYPE
                info.linkname = 'other'
                tar.addfile(info)
            else:
                info.size = len(binary)
                tar.addfile(info, io.BytesIO(binary))
    return blob.getvalue(), bytes(binary)


class CoreIdentityTests(unittest.TestCase):
    def setUp(self):
        self.blob, self.binary = archive()
        self.tag = 'v1.2.3'
        self.name = f'tachyon-core-aarch64-{self.tag}.tar.gz'
        self.release = {'id': 42, 'tag_name': self.tag, 'draft': False, 'prerelease': False, 'assets': [
            {'id': 43, 'state': 'uploaded', 'name': self.name, 'size': len(self.blob),
             'digest': 'sha256:' + hashlib.sha256(self.blob).hexdigest(),
             'browser_download_url': f'https://github.com/{core.REPO}/releases/download/{self.tag}/{self.name}'}]}
        self.ref = {'ref': f'refs/tags/{self.tag}', 'object': {'type': 'tag', 'sha': 'a' * 40}}
        self.annotated = {'sha': 'a' * 40, 'tag': self.tag, 'object': {'type': 'commit', 'sha': 'b' * 40}}
        self.expected = self.identity()

    def identity(self, release=None, ref=None, annotated=None):
        return core.identity(release or self.release, ref or self.ref, annotated or self.annotated)

    def with_bytes(self, blob):
        return {**self.expected, 'archive_bytes': len(blob), 'archive_sha256': hashlib.sha256(blob).hexdigest()}

    def test_exact_identity(self):
        self.assertEqual(self.expected['source_commit'], 'b' * 40)
        self.assertEqual(self.expected['asset_id'], 43)
        self.assertEqual(core.fingerprint(self.expected), core.fingerprint(dict(reversed(list(self.expected.items())))))

    def test_same_tag_release_and_asset_replaced(self):
        release = copy.deepcopy(self.release)
        release['id'] = 99
        release['assets'][0]['id'] = 100
        self.assertNotEqual(core.fingerprint(self.identity(release)), core.fingerprint(self.expected))

    def test_same_tag_digest_replaced(self):
        release = copy.deepcopy(self.release)
        release['assets'][0]['digest'] = 'sha256:' + 'c' * 64
        self.assertNotEqual(self.identity(release), self.expected)

    def test_tag_target_drift(self):
        tag = copy.deepcopy(self.annotated)
        tag['object']['sha'] = 'd' * 40
        self.assertNotEqual(self.identity(annotated=tag), self.expected)

    def test_missing_and_duplicate_assets(self):
        for assets in ([], self.release['assets'] * 2):
            with self.subTest(count=len(assets)), self.assertRaises(ValueError):
                self.identity({**self.release, 'assets': assets})

    def test_wrong_url(self):
        release = copy.deepcopy(self.release)
        release['assets'][0]['browser_download_url'] += '?unexpected'
        with self.assertRaises(ValueError):
            self.identity(release)

    def test_changed_observation_holds(self):
        release = copy.deepcopy(self.release)
        release['assets'][0]['id'] = 100
        with patch.object(core, 'api', side_effect=[self.release, self.ref, self.annotated, release, self.ref]):
            with self.assertRaises(ValueError):
                core.observe(self.tag)
        with patch.object(core, 'observe', return_value=self.identity(release)):
            with self.assertRaises(ValueError):
                core.recheck(self.expected)

    def test_verified_binary(self):
        actual = core.verify_archive(self.blob, self.expected)
        self.assertEqual(actual, {'binary_sha256': hashlib.sha256(self.binary).hexdigest(), 'binary_bytes': len(self.binary)})

    def test_exact_unprefixed_member(self):
        blob, binary = archive(name='tachyon-core-aarch64-v1.2.3')
        self.assertEqual(core.verify_archive(blob, self.with_bytes(blob))['binary_sha256'], hashlib.sha256(binary).hexdigest())

    def test_wrong_member_names_rejected(self):
        for name in ('tachyon-core', 'tachyon-core-aarch64-v9.9.9', 'nested/tachyon-core-aarch64-v1.2.3', 'tachyon-core-x86_64-v1.2.3'):
            blob, _ = archive(name=name)
            with self.subTest(name=name), self.assertRaisesRegex(core.VerificationHold, 'Core binary missing'):
                core.verify_archive(blob, self.with_bytes(blob))

    def test_wrong_digest_or_size(self):
        for expected in ({**self.expected, 'archive_sha256': 'c' * 64}, {**self.expected, 'archive_bytes': 1}):
            with self.subTest(expected=expected), self.assertRaises(ValueError):
                core.verify_archive(self.blob, expected)

    def test_wrong_architecture_duplicate_and_link(self):
        for blob, _ in (archive(machine=62), archive(duplicate=True), archive(link=True)):
            with self.subTest(length=len(blob)), self.assertRaises(ValueError):
                core.verify_archive(blob, self.with_bytes(blob))

    def test_expansion_bound(self):
        with patch.object(core, 'MAX_EXPANDED', 128):
            with self.assertRaises(ValueError):
                core.verify_archive(self.blob, self.expected)

    def test_prerelease_default_rejected(self):
        with self.assertRaises(ValueError):
            self.identity({**self.release, 'prerelease': True})


if __name__ == '__main__':
    unittest.main()
