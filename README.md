# AirTooth

Ton vom iPhone am Windows-PC hören, per **Bluetooth** oder **AirPlay**. So laufen PC-Spiel und Handy auf demselben Kopfhörer.

AirTooth ist ein kleines Symbol in der Infoleiste (Rust). Per Rechtsklick schaltest du Bluetooth und AirPlay einzeln ein oder aus, startest neu oder beendest es.

## Fertig herunterladen

1. Unter [Releases](https://github.com/snickerweb/AirTooth/releases) das ZIP laden und in einen festen Ordner entpacken.
2. Für AirPlay: `uxplay-windows.zip` in den Unterordner `airplay` entpacken (siehe unten).
3. Im Ordner `powershell -ExecutionPolicy Bypass -File .\install.ps1` ausführen. Ohne Autostart genügt ein Doppelklick auf `AirTooth.exe`.

Die exe ist nicht signiert, Windows SmartScreen kann deshalb warnen. Rust wird dafür nicht gebraucht.

## Voraussetzungen (Bauen aus dem Quellcode)

- Windows 11 (oder Windows 10 ab Version 2004)
- [Rust](https://rustup.rs) mit den MSVC-Build-Werkzeugen
- Für Bluetooth: iPhone in den Windows-Einstellungen gekoppelt
- Für AirPlay: [uxplay-windows](https://github.com/leapbtw/uxplay-windows/releases) und der Bonjour-Dienst, iPhone und PC im selben Netz

## Installation

1. Repo klonen.
2. Für AirPlay: `uxplay-windows.zip` (getestet mit 2.0.0.1736) laden und in den Ordner `airplay` im Repo entpacken. Fehlt der Bonjour-Dienst, braucht seine Einrichtung einmal Administratorrechte, siehe die Anleitung von uxplay-windows.
3. In PowerShell ausführen:

```powershell
.\install.ps1
```

Das baut das Programm, legt es in `tray\` ab, richtet den Autostart und eine Desktop-Verknüpfung ein. Fragt die Firewall, erlaube den Zugriff nur für **private** Netzwerke.

## Gut zu wissen

- Es ist kein Windows-Dienst: Dienste haben weder Symbol noch Ton.
- AirTooth beendet eine schon laufende `uxplay-windows.exe`, bevor es seine eigene startet, und trägt den PC-Namen in deren `arguments.txt` ein. Liegt eine solche Datei unter `%ProgramData%\uxplay-windows`, kann sie Vorrang haben.
- Bluetooth: Ein Funkadapter, der gleichzeitig vom iPhone empfängt und an Funkkopfhörer sendet, kann stocken. Dann AirPlay verwenden.
- Lippensynchronität bei AirPlay: Standard ist `-async -al 0.45`. Zum Anpassen eine `airplay.txt` neben die exe legen, mit diesem Inhalt und eigenem Wert. Kommt der Ton nach den Lippen, die Zahl erhöhen, kommt er davor, senken. Danach „Neu starten“. Der Standard wurde mit AirPods am PC ausprobiert.
- Protokoll: `app.log` neben der exe (beim Bauen aus dem Quellcode `tray\app.log`)
- Deinstallieren: Aufgabe „AirTooth“ in der Aufgabenplanung löschen, dann den Ordner.

## Danke

- [UxPlay](https://github.com/FDH2/UxPlay) (GPL-3.0): der AirPlay-Empfänger
- [uxplay-windows](https://github.com/leapbtw/uxplay-windows) von leapbtw: UxPlay als Windows-Programm
- [Lucide](https://lucide.dev) und [Feather](https://feathericons.com): die Symbole
- [tray-icon](https://github.com/tauri-apps/tray-icon) (Tauri) und [windows-rs](https://github.com/microsoft/windows-rs) (Microsoft)

AirTooth ruft UxPlay nur als eigenständiges Programm auf und enthält weder dessen Code noch dessen Dateien. Einzelheiten in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

Entwickelt mit Unterstützung von Claude Code.

## Rechtliches

Privates Projekt ohne Verbindung zu Apple, Microsoft oder der Bluetooth SIG. „AirPlay“ und „iPhone“ sind Marken von Apple Inc., „Bluetooth“ ist eine Marke der Bluetooth SIG, „Windows“ eine Marke von Microsoft. Die Namen dienen nur der Beschreibung.

AirPlay-Empfänger wie UxPlay beruhen auf Reverse Engineering und sind nicht von Apple lizenziert. UxPlay weist selbst darauf hin, dass der rechtliche Status seiner FairPlay-Bibliothek unklar ist. Nutzung auf eigene Verantwortung, keine Garantie.

## Lizenz

[MIT](LICENSE)
