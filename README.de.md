# TombPad · Shadow of the Tomb Raider

[English](README.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Français](README.fr.md) · **Deutsch** · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md)

**[Für Windows herunterladen · TombPad-Windows.zip](https://github.com/scvnkl/shadow-of-the-tomb-raider-dualsense/releases/latest/download/TombPad-Windows.zip)**

TombPad unterstützt den DualSense unter Windows mit PlayStation-Symbolen, Vibration und adaptiven Triggern. Es liest den DualSense direkt aus und stellt dem Spiel einen virtuellen DualShock 4 bereit. Der automatische Start erfolgt über **Epic Games**. Der Spielordner bleibt unverändert.

## Erster Start

1. Lade **TombPad-Windows.zip** herunter und wähle per Rechtsklick **Alle extrahieren**. Lass die mitgelieferte DLL neben TombPad.exe liegen.
2. Verbinde den DualSense über Bluetooth oder USB. Schließe andere Controller-Programme wie DS4Windows oder DSX.
3. Starte **TombPad.exe** per Doppelklick. TombPad verbindet sich mit dem laufenden Spiel oder startet es über Epic. Lass das Fenster offen. Bei anderen Shops starte zuerst das Spiel oder verwende `--wait` und starte das Spiel danach selbst.

**Nur beim ersten Start.** Für die vollständige Steuerung brauchst du den Treiber [ViGEmBus](https://github.com/nefarius/ViGEmBus/releases/tag/v1.22.0). Ist er bereits installiert, überspringe diesen Schritt. Falls die Verbindung fehlschlägt, bietet TombPad an, die offizielle Seite zu öffnen. Der Treiber wird nicht mehr gepflegt. Die Installation erfordert Administratorrechte. Wenn du ihn verwenden möchtest, lade das Installationsprogramm unter **Assets** herunter, führe es aus, starte bei Aufforderung den PC neu und öffne TombPad erneut. Der Treiber wird weder mitgeliefert noch automatisch installiert.

## Adaptive Trigger

Halte **L2** zum Zielen gedrückt. Lass **L1** los und wähle mit dem Steuerkreuz das Profil für R2.

| ↑ Bogen | ↓ Pistole | ← Schrotflinte | → Gewehr |
| --- | --- | --- | --- |
| Zunehmende Spannung | Kurzer Abzugsweg | Starker Widerstand | Impulse |

Auch die Menünavigation kann das Profil ändern. Drücke im Spiel erneut die gewünschte Richtung. Die Effekte folgen deinen Eingaben. TombPad kennt weder Munition noch Treffer oder die aktuell gewählte Waffe.

## Hilfe und Deinstallation

- Bei doppelten Eingaben schließe andere Controller-Programme und deaktiviere gegebenenfalls die Steam-Eingabe für dieses Spiel. Erkennt das Spiel den Controller bereits per USB, probiere **nur Effekte** ohne ViGEmBus.
- Öffne das Terminal im entpackten Ordner und führe `.\TombPad.exe --menu` aus. Wähle **2** zum Warten auf das Spiel, **3** zum Testen der Trigger, **4** zum Spielen ohne Widerstand, **5** für reine Effekte oder **6** zum Zurücksetzen der Trigger.
- Beende TombPad mit **Strg+C** und lösche seinen Ordner. Deinstalliere ViGEmBus über die Windows-Einstellungen nur, wenn keine andere Anwendung den Treiber nutzt.

Inoffizielles Windows-Programm ohne digitale Signatur. Über Bluetooth mit einem Standard-DualSense, ViGEmBus 1.17.333.0 und Epic Definitive Edition 492.0_64 getestet. Andere Shops und USB wurden nicht getestet. Keine Spieldateien enthalten.

[Aus dem Quellcode kompilieren (Englisch)](README.md#build-from-source)
