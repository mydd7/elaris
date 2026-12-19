# SPDX-License-Identifier: GPL-3.0-only

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "benchmark-native-swiftui.sh"
MANIFEST = ROOT / "crates" / "elaris-ui" / "Cargo.toml"


def example_entries(manifest):
    entries, entry = [], None
    for line in manifest.splitlines():
        field = line.strip()
        if field == "[[example]]":
            entry = {}
            entries.append(entry)
        elif field.startswith("["):
            entry = None
        elif entry is not None:
            name, separator, value = field.partition("=")
            if separator:
                entry[name.strip()] = value.strip()
    return entries


class NativeSwiftUiBenchmarkTests(unittest.TestCase):
    def test_benchmarked_example_has_no_required_features(self):
        # The baseline leg of scripts/benchmark-native-swiftui.sh builds this example without
        # native-swiftui, so required-features would make that leg unbuildable.
        self.assertIn("--example native_swiftui", SCRIPT.read_text(encoding="utf-8"))
        examples = {entry["name"].strip('"'): entry for entry in example_entries(MANIFEST.read_text(encoding="utf-8"))}
        self.assertNotIn("required-features", examples.get("native_swiftui", {}))


if __name__ == "__main__":
    unittest.main()
