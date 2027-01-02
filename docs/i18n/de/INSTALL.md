<!-- Translation of docs/INSTALL.md, version 8cb987653b42. The English page prevails. -->
# Installation, Update und Deinstallation

Beide Ausgaben enthalten dieselben zwei Programme und laufen auf Windows 11 (64 Bit) ohne Administratorrechte.

|  | Installationsprogramm | Portable Ausgabe |
|---|---|---|
| Datei | `TabSpace-<version>-win-x64-setup.exe` | `TabSpace-<version>-win-x64-portable.zip` |
| Einsatz | Für die meisten Fälle | USB-Stick, Ausprobieren oder Computer, auf denen keine Installation erlaubt ist |
| Speicherort | `%LocalAppData%\Programs\TabSpace` oder ein Ordner Ihrer Wahl | Ordner, in den Sie das Archiv entpacken |
| Verknüpfungen und Start mit Windows | Auswahl bei der Installation | Start mit Windows in TabSpace unter **Einstellungen** > **Allgemein** |
| Einstellungen | Im Ordner `state` neben dem Programm | Ebenso |
| Update | Neues Installationsprogramm ausführen | Dateien ersetzen und `state` behalten |
| Entfernen | **Einstellungen > Apps > Installierte Apps** | Ordner löschen |

Beide Ausgaben sind unsigniert. Windows kann daher vor einem unbekannten Herausgeber warnen. [So gehen Sie vor](QUICKSTART.md#2-starten). Deaktivieren Sie dafür keine Windows-Schutzfunktion.

## Installationsprogramm

Das Installationsprogramm fragt zuerst nach seiner eigenen Sprache. Die Sprache von TabSpace wählen Sie auf einer späteren Seite.

Wählen Sie zunächst einen Ordner und dann eine Voreinstellung.

- **Standard** bietet Tabs, geteilte Ansicht, Mission Control und Tastenkombinationen. `Alt+Tab` und die Taskleiste bleiben unverändert.
- **Erweitert** bietet zusätzlich die Gruppenansicht für `Alt+Tab` und eine Schaltfläche pro Gruppe in der Taskleiste.

![Auswahl der Voreinstellung im Installationsprogramm](../../images/installer.png)

Auf der nächsten Seite wählen Sie Verknüpfungen, Start mit Windows, `Alt+Tab`, Taskleiste und die experimentelle Funktion [Räume pro Bildschirm](../../SCREEN-SPACES.md) einzeln aus. Letztere ist in beiden Voreinstellungen deaktiviert. Alle Optionen lassen sich später in TabSpace unter **Einstellungen** ändern. Einen [eigenen Raum für Vollbild-Apps](../../SCREEN-SPACES.md) richten Sie direkt in TabSpace ein, da Sie dort die betreffenden Apps auswählen müssen.

Das Installationsprogramm richtet weder Dienste noch Treiber ein, ändert für andere Benutzerkonten nichts und erfordert keinen Neustart.

## Update

Führen Sie das Installationsprogramm der neuen Version aus. Es übernimmt Ordner, Einstellungen, Gruppen, Arbeitsprofile, Sprache und Optionen ohne weitere Rückfragen. Nur die Sprache des Installationsprogramms selbst wird jedes Mal abgefragt.

Läuft TabSpace noch, stellt es zunächst alle Fenster wieder her und beendet sich wie bei `Ctrl+Alt+Shift+Q`. Das Installationsprogramm prüft, ob beides gelungen ist. Andernfalls **ändert es nichts**. TabSpace wird nie zwangsweise beendet. Beim nächsten Start entstehen Ihre Gruppen erneut.

## Deinstallation

Wählen Sie **Einstellungen > Apps > Installierte Apps > TabSpace > Deinstallieren**. TabSpace stellt alle Fenster wieder her und beendet sich. Könnte noch ein Fenster außerhalb des sichtbaren Bereichs liegen, stoppt die Deinstallation und lässt die Dateien für die [Wiederherstellung](RECOVERY.md) an ihrem Platz.

Ihre Einstellungen, Gruppen und Arbeitsprofile bleiben erhalten, sofern Sie der Löschung nicht zustimmen. Bei erneuter Installation im selben Ordner findet TabSpace sie wieder. Dateien, die TabSpace nicht selbst geschrieben hat, werden nie gelöscht.

## Beide Ausgaben auf einem Computer

Es kann immer nur eine Ausgabe von TabSpace laufen. Starten Sie die zweite, öffnet sich in der ersten die Liste der Fenster, die sich gruppieren lassen.

Das Installationsprogramm lässt die portable Kopie samt Einstellungen an ihrem Platz und installiert nichts darüber. Um die Einstellungen zu übernehmen, beenden Sie TabSpace und kopieren den **Ordner `state`** der portablen Ausgabe in den Ordner der installierten Ausgabe. Aktivieren Sie **Mit Windows starten** in der Ausgabe, die Sie behalten. Windows verwendet für beide denselben Autostarteintrag.

## Unbeaufsichtigte Installation

| Option des Installationsprogramms | Wirkung |
|---|---|
| `/VERYSILENT /SUPPRESSMSGBOXES` | Installiert ohne Fenster. Rückgabewert 0 bedeutet Erfolg, jeder andere Wert bedeutet, dass nichts geändert wurde. |
| `/DIR="C:\My folder"` | Legt den Zielordner fest. |
| `/TASKS="startmenu,desktop,startup,alttab,taskbar,screenspaces"` | Aktiviert bei der Erstinstallation genau diese Optionen. |
| `/LANG=en` | Legt die Sprache fest. |
| `/LOG="file"` | Protokolliert die ausgeführten Schritte. Das Protokoll enthält Pfade Ihres Computers. |

Das Deinstallationsprogramm `unins000.exe` im TabSpace-Ordner unterstützt ebenfalls die erste und die letzte Option sowie `/REMOVESETTINGS=yes`.
