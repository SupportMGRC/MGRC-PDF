#!/usr/bin/env python3
"""Give the craft-i18n interface catalogs MGRC-PDF's wording before a build embeds them.

MGRC-PDF reads its translations from a craft-i18n checkout (`CRAFT_I18N_DIR`, at the commit in
`craft-i18n.rev`). Those catalogs are written for the upstream app, so its name appears in both the
English source column and the translations. The source strings in MGRC-PDF's code say "MGRC-PDF"
and "MGRC", so the catalogs are rewritten the same way here: the lookups then match, and no
translated text names the upstream project.

Usage: python packaging/mgrc-i18n.py <craft-i18n checkout>/locales
"""

import re
import sys
from pathlib import Path

# Ordered; the same rules MGRC-PDF's own sources follow.
RULES = [
    (re.compile(r"PDFCraft"), "MGRC-PDF"),
    (re.compile(r"\bPdfCraft\b"), "MGRC-PDF"),
    (re.compile(r"\bArtCraft\b"), "MGRC"),
]
CATALOGS = ("pdfcraft.tsv", "common.tsv")


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    locales = Path(sys.argv[1])
    if not locales.is_dir():
        print(f"error: {locales} is not a craft-i18n locales folder", file=sys.stderr)
        return 1
    changed = 0
    for catalog in sorted(p for name in CATALOGS for p in locales.glob(f"*/{name}")):
        text = catalog.read_text(encoding="utf-8")
        new = text
        for rx, rep in RULES:
            new = rx.sub(rep, new)
        if new != text:
            catalog.write_text(new, encoding="utf-8", newline="")
            changed += 1
    print(f"mgrc-i18n: {changed} catalogs now say MGRC-PDF")
    return 0


if __name__ == "__main__":
    sys.exit(main())
