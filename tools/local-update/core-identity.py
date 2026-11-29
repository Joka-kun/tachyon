#!/usr/bin/env python3
"""Observe and verify official Core bytes without executing or redistributing them."""
import gzip
import hashlib
import io
import json
import os
import re
import subprocess
import sys
import tarfile
import urllib.request
from pathlib import Path
from urllib.parse import urlsplit

REPO = 'Dushnilin/tachyon-core'
TAG = re.compile(r'v[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?')
SHA = re.compile(r'[0-9a-f]{40}')
DIGEST = re.compile(r'[0-9a-f]{64}')
MAX_ARCHIVE = 16 * 1024 * 1024
MAX_EXPANDED = 64 * 1024 * 1024


class VerificationHold(ValueError):
    """Fixed diagnostic messages from local checks, never remote response content."""


def require(ok, message):
    if not ok:
        raise VerificationHold(message)


def fingerprint(identity):
    return hashlib.sha256(json.dumps(identity, sort_keys=True, separators=(',', ':')).encode()).hexdigest()


def api(path):
    return json.loads(subprocess.check_output(['gh', 'api', f'repos/{REPO}/{path}'], timeout=30))


def ref_commit(tag, ref, annotated=None):
    require(ref['ref'] == f'refs/tags/{tag}', 'unexpected tag ref')
    obj = ref['object']
    require(SHA.fullmatch(obj['sha']), 'invalid tag object SHA')
    if obj['type'] == 'commit':
        return obj['sha'], obj['sha']
    require(obj['type'] == 'tag' and annotated is not None, 'unsupported tag object')
    require(annotated['sha'] == obj['sha'] and annotated['tag'] == tag, 'tag object mismatch')
    commit = annotated['object']
    require(commit['type'] == 'commit' and SHA.fullmatch(commit['sha']), 'tag does not resolve to one commit')
    return obj['sha'], commit['sha']


def identity(release, ref, annotated=None, requested=''):
    tag = release['tag_name']
    require(TAG.fullmatch(tag) and (not requested or requested == tag), 'unexpected release tag')
    require(type(release['prerelease']) is bool and release['draft'] is False and
            (requested or release['prerelease'] is False), 'release channel mismatch')
    release_id = release['id']
    require(type(release_id) is int and release_id > 0, 'invalid release ID')
    tag_object, commit = ref_commit(tag, ref, annotated)
    name = f'tachyon-core-aarch64-{tag}.tar.gz'
    url = f'https://github.com/{REPO}/releases/download/{tag}/{name}'
    assets = [a for a in release['assets'] if a['name'] == name]
    require(len(assets) == 1, 'ambiguous or missing ARM64 asset')
    asset = assets[0]
    require(type(asset['id']) is int and asset['id'] > 0 and asset['state'] == 'uploaded', 'invalid asset identity')
    require(asset['browser_download_url'] == url, 'unexpected asset URL')
    digest = asset['digest']
    require(isinstance(digest, str) and digest.startswith('sha256:') and DIGEST.fullmatch(digest[7:]), 'invalid archive digest')
    size = asset['size']
    require(type(size) is int and 0 < size <= MAX_ARCHIVE, 'invalid archive size')
    return {'repository': REPO, 'release_id': release_id, 'tag': tag, 'tag_object_sha': tag_object,
            'source_commit': commit, 'prerelease': release['prerelease'],
            'asset_id': asset['id'], 'asset_name': name,
            'architecture': 'aarch64', 'archive_url': url, 'archive_sha256': digest[7:], 'archive_bytes': size}


def observe(requested=''):
    require(not requested or TAG.fullmatch(requested), 'invalid requested tag')
    release = api(f'releases/tags/{requested}' if requested else 'releases/latest')
    tag = release['tag_name']
    require(TAG.fullmatch(tag), 'invalid release tag')
    ref = api(f'git/ref/tags/{tag}')
    obj = ref['object']
    require(SHA.fullmatch(obj['sha']), 'invalid tag object SHA')
    annotated = api(f"git/tags/{obj['sha']}") if obj['type'] == 'tag' else None
    result = identity(release, ref, annotated, requested)
    again = api(f'releases/tags/{tag}')
    ref_again = api(f'git/ref/tags/{tag}')
    require(result == identity(again, ref_again, annotated, tag), 'release identity changed during observation')
    return result


def verify_archive(blob, expected):
    require(len(blob) == expected['archive_bytes'] and hashlib.sha256(blob).hexdigest() == expected['archive_sha256'], 'archive bytes mismatch')
    expected_name = f"tachyon-core-aarch64-{expected['tag']}"
    require(expected['asset_name'] == expected_name + '.tar.gz', 'archive name mismatch')
    selected = None
    expanded = 0
    count = 0
    with gzip.GzipFile(fileobj=io.BytesIO(blob)) as stream:
        raw = stream.read(MAX_EXPANDED + 1)
    require(len(raw) <= MAX_EXPANDED, 'archive expansion exceeds bounds')
    with tarfile.open(fileobj=io.BytesIO(raw), mode='r:') as archive:
        for member in archive:
            count += 1
            expanded += member.size
            require(count <= 256 and 0 <= expanded <= MAX_EXPANDED, 'archive inventory exceeds bounds')
            if member.name not in (expected_name, './' + expected_name):
                continue
            require(selected is None and member.isfile() and 64 <= member.size <= MAX_EXPANDED, 'invalid or duplicate Core binary')
            stream = archive.extractfile(member)
            require(stream is not None, 'Core member unavailable')
            binary = stream.read(member.size + 1)
            require(len(binary) == member.size, 'Core member size mismatch')
            require(binary[:6] == b'\x7fELF\x02\x01' and int.from_bytes(binary[18:20], 'little') == 183, 'Core is not ELF64 little-endian AArch64')
            selected = {'binary_sha256': hashlib.sha256(binary).hexdigest(), 'binary_bytes': len(binary)}
    require(selected is not None, 'Core binary missing')
    return selected


class OfficialRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        parsed = urlsplit(newurl)
        require(parsed.scheme == 'https' and parsed.hostname in {'github.com', 'release-assets.githubusercontent.com', 'objects.githubusercontent.com'}, 'unexpected release redirect')
        return super().redirect_request(req, fp, code, msg, headers, newurl)


def fetch_archive(expected):
    opener = urllib.request.build_opener(OfficialRedirect())
    with opener.open(expected['archive_url'], timeout=30) as response:
        return response.read(expected['archive_bytes'] + 1)


def recheck(expected):
    require(observe(expected['tag']) == expected, 'Core release identity changed; fresh qualification required')


def main():
    mode = sys.argv[1]
    if mode == 'discover':
        current = observe(os.environ.get('REQUESTED_CORE', ''))
        with open(os.environ['GITHUB_OUTPUT'], 'a') as out:
            print('identity=' + json.dumps(current, separators=(',', ':')), file=out)
            print('identity_sha=' + fingerprint(current), file=out)
    elif mode == 'verify':
        current = json.loads(os.environ['CORE_IDENTITY'])
        require(fingerprint(current) == os.environ['CORE_IDENTITY_SHA'], 'identity fingerprint mismatch')
        print('CORE_VERIFY: check release identity', flush=True)
        recheck(current)
        print('CORE_VERIFY: download official archive', flush=True)
        blob = fetch_archive(current)
        print('CORE_VERIFY: check archive and expected ELF member', flush=True)
        binary = verify_archive(blob, current)
        print('CORE_VERIFY: recheck release identity', flush=True)
        recheck(current)
        result = {**current, **binary, 'identity_sha256': fingerprint(current), 'distribution': 'official_upstream_only', 'byte_verification': 'PASS'}
        Path('core-verified.json').write_text(json.dumps(result, indent=2) + '\n')
    else:
        raise ValueError('unsupported mode')


if __name__ == '__main__':
    try:
        main()
    except VerificationHold as error:
        print('CORE_IDENTITY_HOLD:', str(error))
        raise SystemExit(78)
    except (ValueError, KeyError, TypeError, IndexError, OSError, tarfile.TarError, EOFError, subprocess.SubprocessError) as error:
        print('CORE_IDENTITY_HOLD:', type(error).__name__)
        raise SystemExit(78)
