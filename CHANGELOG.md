# Änderungen

Versionen folgen [Semantic Versioning](https://semver.org/lang/de/): HAUPT.NEBEN.PATCH.

## 1.1.0 – 2026-12-15

- Bluetooth und AirPlay lassen sich einzeln ein- und ausschalten, auch beide zugleich
- Höhere Priorität für den AirPlay-Empfänger gegen Aussetzer beim Spielen

## 1.0.2 – 2026-12-15

- AirPlay: Ton und Video auf dem iPhone laufen synchron
- Verzögerung einstellbar über `airplay.txt`

## 1.0.1 – 2026-12-15

- Fertiger Download als ZIP, läuft ohne Rust und ohne zusätzliche Laufzeitpakete
- Die exe hat ein eigenes Symbol und Versionsangaben
- Der Ordner `airplay` darf direkt neben der exe liegen

## 1.0.0 – 2026-12-15

Erste veröffentlichte Version.

- Symbol in der Infoleiste mit Umschalter Bluetooth / AirPlay
- Autostart über die Aufgabenplanung, Wächter startet nach Fehlern neu
- AirPlay-Name folgt dem PC-Namen
