"""Exact Tauri CLI 2.13.1 NSIS payload contract, including negative controls.

Upstream crates/tauri-bundler/src/bundle.rs patch_binary replaces the first
BUNDLE_VAR_TOKEN, then bundle_project restores the unsigned original.
"""
import hashlib

UNKNOWN = b"__TAURI_BUNDLE_TYPE_VAR_UNK"
NSIS = b"__TAURI_BUNDLE_TYPE_VAR_NSS"


def verify(compiled, embedded):
    offset = compiled.find(UNKNOWN)
    if offset < 0:
        raise AssertionError("Tauri bundle marker not present in compiled executable")
    expected = compiled[:offset] + NSIS + compiled[offset + len(UNKNOWN):]
    if embedded != expected:
        raise AssertionError("NSIS embedded payload has changes beyond the exact upstream marker patch")
    return {
        "marker_offset": offset,
        "old_marker": UNKNOWN.decode("ascii"),
        "new_marker": NSIS.decode("ascii"),
        "expected_payload_sha256": hashlib.sha256(expected).hexdigest(),
        "all_other_bytes_identical": True,
    }


if __name__ == "__main__":
    original = b"MZ" + UNKNOWN + b"/body/" + UNKNOWN + b"/tail"
    expected = original.replace(UNKNOWN, NSIS, 1)
    assert verify(original, expected)["marker_offset"] == 2
    for invalid in (original, expected[:-1] + b"!", expected + b"!", expected.replace(UNKNOWN, NSIS)):
        try:
            verify(original, invalid)
        except AssertionError:
            pass
        else:
            raise AssertionError("Integrity check accepted unexpected byte difference")
    print("Exact NSIS marker patch accepted; unchanged marker, body change, size change and second patch rejected.")
