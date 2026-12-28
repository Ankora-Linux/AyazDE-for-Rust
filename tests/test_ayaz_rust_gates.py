#!/usr/bin/env python3
"""AyazDE for Rust — Saf Rust, WebKitGTK/Tauri yoksulluğu ve .deb/ISO hazırlık kapısı."""
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main() -> int:
    failures: list[str] = []

    # 1. Tum Cargo.toml ve Cargo.lock dosyalarinda WebKitGTK / Tauri / Node bagimliligi yasagi
    # (description/yorum satirlarindaki "WebKitGTK/Tauri yok" aciklamalarini dislar)
    dep_line = re.compile(
        r"^\s*(?:name\s*=\s*\")?(webkit2gtk|tauri|wry|tao|javascriptcore)[\w-]*\s*(?:=|\"|$)",
        re.IGNORECASE | re.MULTILINE,
    )
    for manifest in sorted(ROOT.rglob("Cargo.toml")) + sorted(ROOT.rglob("Cargo.lock")):
        txt = manifest.read_text(encoding="utf-8", errors="replace")
        cleaned = "\n".join(
            line for line in txt.splitlines() if not line.lstrip().startswith("#")
        )
        m = dep_line.search(cleaned)
        if m:
            failures.append(f"{manifest.relative_to(ROOT)} icinde yasakli bagimlilik: {m.group(1)}")

    # 2. Web tabanli src/ veya package.json kalintisi olmamali
    for web_art in ("package.json", "package-lock.json", "node_modules", "src/index.html"):
        if (ROOT / web_art).exists():
            failures.append(f"Saf Rust deposunda web kalintisi bulundu: {web_art}")

    # 3. system-core/os/openbox/rc.xml varsa XML gecerliligini dogrula
    ob_rc = ROOT / "system-core/os/openbox/rc.xml"
    if ob_rc.is_file():
        try:
            ET.parse(ob_rc)
            print("[OK  ] system-core/os/openbox/rc.xml XML gecerli.")
        except ET.ParseError as exc:
            failures.append(f"openbox rc.xml ayrıştırma hatası: {exc}")

    if failures:
        for item in failures:
            print(f"[HATA] {item}")
        return 1

    print("[OK  ] AyazDE for Rust saf Rust ve WebKitGTK-yok kapilari gecti.")
    return 0


if __name__ == "__main__":
    sys.exit(main())