<div align="center">

<img src="../traypad-icon.png" alt="TrayPad" width="112">

# TrayPad

[English](../../README.md) · [Español](README.es.md) · [Français](README.fr.md) · **Deutsch** · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md)

</div>

![TrayPad 1.5.0 mit schwarzem Editor, roten Leisten und Registerschaltflächen](../traypad-1.5.0-screenshot.png)

**Ein Notizblock im Infobereich von Windows 11 x64.**

Schwarzer AMOLED-Editor, farblich anpassbare Akzentleisten und Register ohne Beschriftung. TrayPad arbeitet lokal, ohne Telemetrie und ohne Internetverbindung.

> Maschinell übersetzte Kurzanleitung, noch nicht geprüft. Dokumentationsübersetzungen bedeuten keine lokalisierte Anwendungsoberfläche. Das ausführliche englische Handbuch bleibt maßgeblich.

## Download und Installation

Verwenden Sie die neueste stabile Version. Diese Anleitung beschreibt TrayPad 1.5.0.

[Neueste stabile Version](https://github.com/SeanShaffer88/TrayPad/releases/latest)

- [Windows-Setup](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/TrayPad-v1.5.0-x64-Setup.exe)
- [Eigenständiges ZIP](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/TrayPad-v1.5.0-windows-x64.zip)
- [SHA-256-Prüfsummen](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/SHA256SUMS.txt)

Laden Sie nur von der offiziellen GitHub-Veröffentlichung herunter und vergleichen Sie SHA-256 mit der veröffentlichten Prüfsumme. Setup enthält eine AppWrap-signierte Nutzlast, ist jedoch nicht Windows-Authenticode-signiert. Umgehen Sie Warnungen nicht automatisch; wenn Herkunft oder Datei nicht überprüfbar sind, brechen Sie ab. Eine Hash-Übereinstimmung bestätigt Integrität, nicht unabhängig den Herausgeber.

Setup installiert für das aktuelle Konto. Start bei der Anmeldung ist optional und standardmäßig deaktiviert; bei Aktivierung startet TrayPad verborgen im Infobereich. Alternativ ZIP entpacken und `TrayPad.exe` ohne Installation ausführen. Beide speichern unter `%APPDATA%\TrayPad\`; das ZIP hat kein separates Profil beim Programm.

## Kurzanleitung

- Infobereichssymbol anklicken zum Anzeigen/Ausblenden; Rechtsklick für Always On Top oder Exit TrayPad.
- Das Fenster ist unten rechts im nutzbaren Arbeitsbereich verankert. Obere Leiste für Höhe, linke Leiste für Breite ziehen. Doppelklick oben zum Einrollen/Wiederherstellen; Rechtsklick für Farbauswahl. Apply speichert, Cancel stellt wieder her.
- + für ein Register, Doppelklick zum Umschalten zwischen Text und editierbarem Markdown. Weißer Punkt kennzeichnet Markdown; kein vollständiger Markdown-Renderer. Mittelklick schließt; Rückgängig-Pfeil bei + stellt die letzten drei wieder her, auch nach Neustart.
- X oder Esc speichert und verbirgt; ohne verfügbares Tray-Symbol wird minimiert. Exit TrayPad beendet normal. Text wird während der Eingabe gespeichert.

**Tastenkürzel**

- Alles wählen / Textgröße / zurücksetzen: `Ctrl + A`, `Ctrl + scroll`, `Ctrl + 0`.
- Hinzufügen / wechseln / wiederherstellen: `Ctrl + T`, `Ctrl + Tab`, `Ctrl + Shift + Tab`, `Ctrl + Shift + T`.
- Einrollen / Farbe / Größe (linke Alt-Taste): `Ctrl + left Alt + R`, `Ctrl + left Alt + C`, `Ctrl + left Alt + arrows`. AltGr: Right Alt.

## Update und Datensicherheit

Ein geprüftes kompatibles Update zeigt nur Fortschritt, behält Verknüpfungs- und Startoptionen und beendet TrayPad normal zum Speichern. Es startet nur eine zuvor laufende Anwendung im ursprünglichen sichtbaren oder versteckten Zustand neu. Eine zuvor geschlossene Anwendung bleibt geschlossen. Inkompatible Installationen erfordern Prüfung. Scheitert ein Update vor dem Schreiben, kann Setup die geprüfte frühere Anwendung erneut öffnen; nicht gewaltsam schließen oder Erfolg annehmen.

Deinstallation über Installierte Apps erhält Notizen und Einstellungen, auch geschlossene Register. Sichern Sie `%APPDATA%\TrayPad\` vor dem Downgrade; alte Programme lesen das v3-Inventar nicht. Gesperrte oder unlesbare Notizen werden nicht ersetzt. Bei Speicherfehlern Änderungen kopieren oder Sperre lösen und mit Esc erneut versuchen.

Native Tests für 1.5.0 prüften sichtbar/versteckt/geschlossen, synthetische Notizen und Verknüpfungen. In den qualifizierten Fällen wurden keine Konsolenfenster beobachtet, ohne Garantie für sämtliche Windows-Konfigurationen. Physische Monitore mit verschiedenen DPI müssen separat geprüft werden.

[Vollständiges Handbuch (Englisch)](../../README.md) · [Installation und Update](../../README.md#install-or-run-without-setup) · [Lokale Daten](../../README.md#local-data) · [Änderungsverlauf](../../CHANGELOG.md) · [MIT-Lizenz](../../LICENSE)

<!-- Source: TrayPad main 3f93ca425cee1092903d0d3e7e362aad45f575a2 and README pilot; machine translated, review pending. -->
