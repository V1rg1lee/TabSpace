<!-- Translation of README.md, version 4128d425d43a. The English page prevails. -->
<p align="center"><img src="../../../assets/tabspace.svg" alt="TabSpace-Logo" width="104"></p>

<h1 align="center">TabSpace</h1>

<p align="center"><b>Mehr Ordnung auf Ihrem Windows-Desktop.</b><br>
App-übergreifende Tabs, geteilte Ansicht, Mission Control und eigene Räume für jeden Bildschirm in einem kleinen nativen Programm.</p>

<p align="center"><a href="https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.1"><img alt="TabSpace 0.6.1-alpha.1 herunterladen" src="https://img.shields.io/badge/Download-v0.6.1--alpha.1-brightgreen?style=for-the-badge"></a>
<a href="https://github.com/V1rg1lee/TabSpace"><img alt="TabSpace auf GitHub einen Stern geben" src="https://img.shields.io/badge/Star-on%20GitHub-4257C9?style=for-the-badge&amp;logo=github"></a></p>

<p align="center">
<a href="QUICKSTART.md#voraussetzungen"><img alt="Windows 11, 64 Bit" src="https://img.shields.io/badge/Windows%2011-x64-4257C9"></a>
<a href="../../../ARCHITECTURE.md"><img alt="In Rust geschrieben" src="https://img.shields.io/badge/Rust-native-4257C9"></a>
<a href="../../../LICENSE"><img alt="MIT-Lizenz" src="https://img.shields.io/badge/license-MIT-2F6F7E"></a>
<a href="KNOWN-ISSUES.md"><img alt="Stand: Alpha" src="https://img.shields.io/badge/state-alpha-B3541E"></a>
</p>

<p align="center">
<a href="#tabspace-beziehen"><b>TabSpace beziehen</b></a> · <a href="QUICKSTART.md"><b>Schnellstart</b></a> · <a href="USER_GUIDE.md"><b>Benutzerhandbuch</b></a> · <a href="KNOWN-ISSUES.md">Bekannte Probleme</a> · <a href="#weitere-informationen">Alle Anleitungen</a>
</p>

<!-- languages: links to the translated README that exist, and nothing else. The translations do not follow this part. -->
<p align="center"><a href="../../../README.md">English</a> · <a href="../fr/README.md">Français</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../ja/README.md">日本語</a> · Deutsch · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ko/README.md">한국어</a> · <a href="../nl/README.md">Nederlands</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ru/README.md">Русский</a> · <a href="../pl/README.md">Polski</a> · <a href="../tr/README.md">Türkçe</a> · <a href="../it/README.md">Italiano</a> · <a href="../vi/README.md">Tiếng Việt</a> · <a href="../id/README.md">Bahasa Indonesia</a> · <a href="../uk/README.md">Українська</a> · <a href="../th/README.md">ไทย</a> · <a href="../hi/README.md">हिन्दी</a></p>
<!-- end of the languages -->

![Vorführung mit einem Terminal, das beim Ablegen auf einer Gruppe zum Tab wird, zwei Tabs nebeneinander, einem Raumwechsel per Ziehen in Mission Control, unabhängigen Raumwechseln auf zwei Bildschirmen, einem Vollbildvideo mit eigenem Raum und der Wiederherstellung eines Arbeitsprofils über die Befehlspalette](../../images/tabspace.gif)

*TabSpace auf zwei Bildschirmen in Originalgeschwindigkeit. [Als Video ansehen](../../images/tabspace.mp4).*

Zehn Fenster offen und immer das falsche im Vordergrund? TabSpace bündelt verwandte Fenster unter einer Tableiste, **auch wenn sie zu verschiedenen Apps gehören**. Editor, Terminal und Dokumentation lassen sich gemeinsam verschieben, in der Größe ändern oder in einen anderen Raum bringen. Sie finden jedes Fenster über seinen Namen oder sehen auf einem Bildschirm alles im Überblick.

- **Ihre Fenster bleiben gewöhnliche Fenster.** TabSpace schleust keinen Code ein, bindet keine Fenster in andere Programme ein und läuft ohne Administratorrechte. Beim Beenden kehren die Fenster an ihren Platz zurück.
- **Geringer Ressourcenbedarf.** Ein 2 MB großes Rust-Programm, etwa 7 MB privater Arbeitsspeicher bei einer Gruppe und keine messbare Last im Leerlauf. [Messwerte](#ressourcenbedarf-und-reaktionszeiten).
- **Alles bleibt auf Ihrem PC.** Keine Administratorrechte, kein Konto, kein Netzwerkcode, keine Telemetrie. Die portable Ausgabe kommt ohne Installation aus.

> **Alphaversion.** Bisher nur auf einem Computer getestet. Merken Sie sich zuerst **`Ctrl+Alt+Shift+Q`**. Damit stellen Sie alle Fenster wieder her und beenden TabSpace. Lesen Sie dann die [bekannten Probleme](KNOWN-ISSUES.md).

## TabSpace beziehen

Sie benötigen Windows 11 (64 Bit). Administratorrechte oder zusätzliche Komponenten sind nicht erforderlich.

Auf der [Releaseseite](https://github.com/V1rg1lee/TabSpace/releases) stehen zwei Dateien zur Wahl. Beide enthalten dieselben Programme.

- **Installationsprogramm** `TabSpace-<version>-win-x64-setup.exe` für Ihr Benutzerkonto mit Verknüpfungen, wählbaren Optionen, Updates unter Beibehaltung Ihrer Einstellungen und einer Deinstallationsfunktion.
- **Portable Ausgabe** `TabSpace-<version>-win-x64-portable.zip` zum Entpacken in einen eigenen Ordner. Starten Sie anschließend `tabspace.exe`.

Beide Dateien sind noch unsigniert. Windows kann daher vor einem unbekannten Herausgeber warnen. Der [Schnellstart](QUICKSTART.md) führt Sie durch alle Schritte einschließlich der Dateiprüfung. [Auswahl, Updates und Deinstallation](INSTALL.md)

**Aus dem Quellcode erstellen.** Sie benötigen Git, Rust ab Version 1.88 und die C++-Tools von Visual Studio.

```powershell
git clone https://github.com/V1rg1lee/TabSpace.git
cd TabSpace
powershell -ExecutionPolicy Bypass -File .\build.ps1
.\tabspace.exe
```

Neben der Uhr erscheint ein Symbol.

## Funktionen

### App-übergreifende Tabs

Mit `Ctrl+Alt+G` fassen Sie Fenster unter einer Tableiste zusammen. Ziehen Sie ein Fenster auf die Leiste, um es hinzuzufügen, oder einen Tab heraus, um ihn herauszulösen. Sie können Tabs anheften, benennen, einfärben, sortieren und mehrere gemeinsam verschieben. Zeigen Sie mit der Maus auf einen Tab, um eine Vorschau zu sehen. Apps mit Administratorrechten bleiben außen vor. [Tabs](../../TABS.md)

![Ein Terminal wird auf der Tableiste einer Gruppe mit Editor und Verlauf abgelegt. Eine Karte zeigt die Zielposition.](../../images/real-tabs.png)

### Geteilte Ansicht

Zeigen Sie zwei bis vier Tabs einer Gruppe neben- oder übereinander an. Ziehen Sie an den Trennlinien, um die Größe anzupassen. Die Gruppe lässt sich weiterhin als Ganzes verschieben. [Geteilte Ansicht](../../LAYOUTS.md)

![Editor und Terminal nebeneinander unter derselben Tableiste](../../images/real-split.png)

### Mission Control

Mit `Ctrl+Alt+M` sehen Sie alle Räume, Gruppen und Fenster samt Livevorschau auf einem Bildschirm. Tippen Sie zum Suchen oder ziehen Sie eine Gruppe in einen anderen Raum. [Möglichkeiten](USER_GUIDE.md#mission-control)

| Alles auf einem Bildschirm | Von einem Raum in den anderen |
|---|---|
| ![Mission Control mit den Räumen oben und einer Gruppe und einem Fenster darunter](../../images/real-mission.png) | ![Ein Fenster wird in einen anderen Raum gezogen. Eine Karte zeigt das Ziel.](../../images/real-mission-drag.png) |

### Eigene Räume für jeden Bildschirm

Windows wechselt den Desktop auf allen Bildschirmen gleichzeitig. Mit dieser Option **wechseln Sie auf einem Bildschirm den Raum, während der andere unverändert bleibt**. Die Funktion ist experimentell und standardmäßig deaktiviert. [Anleitung und Grenzen](../../SCREEN-SPACES.md)

![Der Hauptbildschirm zeigt nun den Raum „Research“, der zweite Bildschirm bleibt unverändert.](../../images/real-screens.png)

|  | Windows-Desktops | Räume pro Bildschirm |
|---|---|---|
| Erstellt von | Windows. TabSpace verschiebt Gruppen zwischen den Desktops. | TabSpace, zusätzlich zu den Windows-Desktops |
| Wechsel | Alle Bildschirme gemeinsam | Einzeln oder bei gekoppelten Bildschirmen gemeinsam |
| Bedienung | Vier Finger, `Win+Ctrl+arrows`, Taskansicht | Mission Control, Befehlspalette, eigene Tastenkombinationen oder Gesten |
| Taskleiste und Alt+Tab von Windows | Zeigen die Fenster des aktuellen Desktops | Zeigen alle Fenster. Wählen Sie eines aus, um in seinen Raum zu wechseln. |

### Arbeitsprofile

Speichern Sie die Gruppen, Positionen und Anordnungen eines Projekts unter einem Namen, um sie später wiederherzustellen. TabSpace zeigt vorab, was sich verschiebt. Fehlende Apps starten nur auf Wunsch. Alle Fenster bleiben geöffnet und die Wiederherstellung lässt sich rückgängig machen. [Arbeitsprofile](../../WORKSPACES.md)

![Vorschau der Wiederherstellung, bevor sich ein Fenster bewegt](../../images/real-workspace.png)

### Alles per Tastatur

Mit `Ctrl+Alt+P` finden Sie Befehle, Tabs, Gruppen, Räume und Arbeitsprofile nach Namen. Mit `Ctrl+Alt+S` wechseln Sie zwischen Gruppen und Fenstern. Alle Tastenkombinationen sind änderbar. Für Skripte gibt es eine [Befehlszeile](../../CLI.md). [Befehle](../../COMMANDS.md)

| Befehlspalette | Tastenkombinationen |
|---|---|
| ![Befehlspalette mit einem über seinen Namen gefundenen Arbeitsprofil](../../images/real-palette.png) | ![Einstellungen zum Ändern aller Tastenkombinationen](../../images/shortcuts-light.png) |

### Auf Wunsch

Diese Funktionen sind anfangs ausgeschaltet. Jede lässt sich per Schaltfläche wieder deaktivieren.

- **`Alt+Tab` für Gruppen** und **eine Schaltfläche pro Gruppe in der Taskleiste**. [Anleitung](../../INTEGRATION.md)
- **Aktive Ecken, Bildschirmränder und Mausgesten**. [Eingabe](../../INPUTS.md), [Touchpad](../../GESTURES.md)
- **Regeln** für neue Fenster, etwa „Terminals zur Gruppe *Development* hinzufügen“. [Regeln](../../WORKSPACES.md)
- **Eigener Raum für Vollbild-Apps**, auch für virtuelle Maschinen gedacht. Bisher nur simuliert, **auf keiner echten virtuellen Maschine getestet**. [Einzelheiten](../../VIRTUAL-MACHINES.md)

## Vier Begriffe

|  |  |
|---|---|
| **Tab** | Ein Fenster in einer Tableiste |
| **Gruppe** | Fenster unter einer Tableiste, die sich gemeinsam verschieben lassen |
| **Raum** | Der Ort, an dem sich Gruppen und Fenster befinden. Das kann ein Windows-Desktop oder ein [Raum eines Bildschirms](../../SCREEN-SPACES.md) sein. |
| **Arbeitsprofil** | Eine Datei, in der Sie Ihre Anordnung unter einem Namen für später speichern. |

## Wenn etwas schiefgeht

Während ein Tab zu sehen ist, liegen die anderen Fenster der Gruppe **knapp außerhalb des sichtbaren Bildschirmbereichs**. TabSpace schließt, minimiert oder versteckt sie nicht. So holen Sie die Fenster zurück.

|  |  |
|---|---|
| Sie beenden TabSpace oder drücken `Ctrl+Alt+Shift+Q` | Alle Fenster kehren zurück. |
| TabSpace stürzt ab | Ein separater Überwachungsprozess stellt die Fenster innerhalb weniger Sekunden wieder her. |
| Beide Prozesse stoppen gleichzeitig | Fenster können außer Sicht bleiben, **bis** Sie auf `restore-windows.cmd` doppelklicken oder TabSpace neu starten. |

Diese Fälle wurden mit eigens dafür erstellten Fenstern auf einem Computer getestet. Eine Garantie gibt es nicht. Speichern Sie Ihre Arbeit wie gewohnt. [Wiederherstellung Schritt für Schritt](RECOVERY.md)

## Ressourcenbedarf und Reaktionszeiten

Eine Gruppe mit drei Fenstern auf einem Computer am 28. Dezember 2026. Abwechselnd je zwei Durchläufe.

|  | TabSpace 0.5.4 | WindowTabs 2026.11.20 |
|---|---|---|
| Privater Arbeitsspeicher | 6,7 / 6,8 MB | 39,1 / 39,4 MB |
| Vom Klick auf den Tab bis zur Aktivierung des Fensters, Median | 9,5 / 9,0 ms | 25,7 / 26,0 ms |
| Vom Klick auf den Tab bis zur Anzeige auf dem Bildschirm, Median | 45,7 / 45,7 ms | 177 / 175 ms |
| Abstand zwischen Teilfenstern beim Ziehen an einer Titelleiste in der geteilten Ansicht, 95. Perzentil | 22 / 22 px | **14 / 14 px** |

Diese Werte stammen aus einer früheren Version. Für 0.6.1-alpha.1 gibt es [nur einen Vergleich mit 0.6.0](../../BENCHMARKS.md#languages-061-alpha1) (7,0 MB sowie 47,5 und 48,3 ms bis zur Anzeige). [WindowTabs](https://github.com/leafOfTree/WindowTabs) bietet weitere Funktionen und sein Speicherbedarf schließt die .NET-Laufzeitumgebung ein. Auf anderen Computern können die Ergebnisse abweichen. [Methode und sämtliche Messwerte](../../BENCHMARKS.md)

## Weitere Informationen

| Bedienung |  |
|---|---|
| Einstieg | [Schnellstart](QUICKSTART.md) · [Installation, Update und Deinstallation](INSTALL.md) · [Benutzerhandbuch](USER_GUIDE.md) · [Wiederherstellung](RECOVERY.md) · [Bekannte Probleme](KNOWN-ISSUES.md) |
| Anordnen | [Tabs](../../TABS.md) · [Geteilte Ansicht](../../LAYOUTS.md) · [Arbeitsprofile und Regeln](../../WORKSPACES.md) · [Räume pro Bildschirm](../../SCREEN-SPACES.md) · [Virtuelle Maschinen](../../VIRTUAL-MACHINES.md) |
| Steuern | [Befehle](../../COMMANDS.md) · [Tastenkombinationen, Ecken und Ränder](../../INPUTS.md) · [Touchpad](../../GESTURES.md) · [Fensterwechsler, Alt+Tab und Taskleiste](../../INTEGRATION.md) · [Befehlszeile](../../CLI.md) |

| Zum Projekt |  |
|---|---|
| Stand | [Status](../../STATUS.md) · [Kompatibilität](../../COMPATIBILITY.md) · [Messwerte](../../BENCHMARKS.md) · [Bereit für eine Alphaversion?](../../READINESS.md) |
| Technik | [Architektur](../../../ARCHITECTURE.md) · [Format der Arbeitsprofile](../../PROFILES.md) |
| Entwicklung | [Planung](../../../ROADMAP.md) · [Änderungsprotokoll](../../../CHANGELOG.md) |

## Mitmachen

[Problem oder Idee melden](https://github.com/V1rg1lee/TabSpace/issues/new/choose) · [Mitwirken, kompilieren und testen](../../../CONTRIBUTING.md) · [Sicherheitsproblem melden](../../../SECURITY.md)

**Übersetzen.** Die englische Benutzeroberfläche dient als Vorlage. Pro Sprache genügt eine Textdatei. Kompilieren ist nicht erforderlich. [Anleitung zum Übersetzen](../../../TRANSLATING.md)

## Lizenz

[MIT](../../../LICENSE) erlaubt die freie Nutzung, Änderung und Weitergabe unter Beibehaltung des Urheberrechtshinweises. Es gibt keine Gewährleistung. Für Komponenten Dritter in den ausführbaren Dateien gelten die [Lizenzhinweise](../../../THIRD-PARTY-NOTICES.txt).
