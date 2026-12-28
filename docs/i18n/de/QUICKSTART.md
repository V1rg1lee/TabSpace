<!-- Translation of docs/QUICKSTART.md, version a413ebbe21b1. The English page prevails. -->
# Schnellstart

Vom Download bis zur ersten Gruppe dauert es etwa zehn Minuten. Programmierkenntnisse brauchen Sie keine.

## Voraussetzungen

- **Windows 11 (64 Bit)** mit einem Intel- oder AMD-Prozessor. Windows 10 und ARM wurden nicht getestet.
- Sie benötigen weder Administratorrechte noch ein Visual C++-Paket noch ein Konto.

TabSpace ist eine **Alphaversion, die bisher auf einem Computer getestet wurde**. Speichern Sie vor dem ersten Versuch Ihre Arbeit und lesen Sie die [bekannten Probleme](KNOWN-ISSUES.md).

## 1. Herunterladen

<!-- before the release -->
> **Noch nicht veröffentlicht.** Die erste Version wird auf der unten verlinkten Seite erscheinen. Bis dahin können Sie TabSpace nur [aus dem Quellcode erstellen](README.md#tabspace-beziehen).
<!-- end -->

1. Öffnen Sie die [Releaseseite](https://github.com/V1rg1lee/TabSpace/releases). Nur dort veröffentlicht das Projekt seine Dateien. Laden Sie `SHA256SUMS.txt` und eine der folgenden Dateien herunter. Beide enthalten dieselben Programme.
   - `TabSpace-<version>-win-x64-setup.exe` ist das **Installationsprogramm** für die meisten Nutzerinnen und Nutzer.
   - `TabSpace-<version>-win-x64-portable.zip` ist die **portable Ausgabe** ohne Installation. [Welche Ausgabe passt zu mir?](INSTALL.md)
2. **Prüfen Sie die Datei.** Klicken Sie im Downloadordner mit der rechten Maustaste auf eine freie Stelle, wählen Sie **Im Terminal öffnen** und geben Sie Folgendes ein.

   ```powershell
   Get-FileHash .\TabSpace-*
   ```

   Das Ergebnis muss bis auf die Groß- und Kleinschreibung mit dem Wert in `SHA256SUMS.txt` übereinstimmen. Löschen Sie die Datei, falls der Wert abweicht.
3. Nur bei der portablen Ausgabe klicken Sie mit der rechten Maustaste auf das Archiv und wählen **Alle extrahieren…**. Wählen Sie einen eigenen Ordner wie `Documents\TabSpace`. Vermeiden Sie `Program Files`, da TabSpace seine Einstellungen im Programmordner speichert.

## 2. Starten

- **Installationsprogramm** per Doppelklick öffnen und den Anweisungen folgen. Im Zweifel wählen Sie **Standard**. Sie können später alles ändern.
- **Portable Ausgabe** per Doppelklick auf `tabspace.exe` im entpackten Ordner starten.

Neben der Uhr erscheint ein Symbol, manchmal hinter dem Pfeil `^`. Ziehen Sie es heraus, damit es sichtbar bleibt.

**Windows kann vor einem unbekannten Herausgeber warnen**, da das Programm nicht signiert ist. Wenn die Prüfung oben erfolgreich war, wählen Sie **Weitere Informationen** und dann **Trotzdem ausführen**. Falls Smart App Control oder eine Unternehmensrichtlinie den Start ohne Auswahlmöglichkeit blockiert, können Sie TabSpace auf diesem Computer nicht verwenden. Deaktivieren Sie dafür keine Windows-Schutzfunktion.

## 3. Beenden und Fenster zurückholen

| Ziel | Vorgehen |
|---|---|
| Alle Fenster wiederherstellen und TabSpace beenden | **`Ctrl+Alt+Shift+Q`** oder Symbol > **Alles wiederherstellen und beenden** |
| Dasselbe, wenn nichts reagiert | Startmenü > **Fenster wiederherstellen (TabSpace)** oder `restore-windows.cmd` neben `tabspace.exe` |

In beiden Fällen bleiben Ihre Apps geöffnet. Mehr dazu unter [Wiederherstellung](RECOVERY.md).

## 4. Gruppe erstellen

1. Öffnen Sie zwei oder drei Fenster, etwa einen Browser, einen Ordner und ein Textdokument.
2. Drücken Sie **`Ctrl+Alt+G`**. Wählen Sie die Fenster mit den Pfeiltasten und Space aus und drücken Sie Enter.
3. Über den Fenstern erscheint eine Tableiste mit einem Tab pro Fenster. Klicken Sie auf einen Tab oder wechseln Sie mit `Ctrl+Alt+→` und `Ctrl+Alt+←`.

Ziehen Sie die Gruppe an der Tableiste. Alle Fenster bewegen sich gemeinsam. Probieren Sie dann Folgendes aus.

| Ziel | Vorgehen |
|---|---|
| Fenster hinzufügen | Ziehen Sie es an der Titelleiste auf die Tableiste. |
| Fenster herauslösen | Ziehen Sie seinen Tab von der Tableiste weg. |
| Zwei Fenster gleichzeitig sehen | Ziehen Sie einen Tab über sein Fenster an einen Rand. Wenn die Fläche blau wird, lassen Sie los. Die [geteilte Ansicht](../../LAYOUTS.md) öffnet sich. |
| Weitere Möglichkeiten anzeigen | Klicken Sie mit der rechten Maustaste auf einen Tab. |

![Ein Terminal wird auf der Tableiste einer Gruppe abgelegt. Eine Karte zeigt die Zielposition.](../../images/real-tabs.png)

## 5. Überblick gewinnen

Drücken Sie **`Ctrl+Alt+M`** für Mission Control. Oben sehen Sie Ihre Räume, darunter die Gruppen und Fenster. Klicken Sie auf ein Fenster, um dorthin zu wechseln, ziehen Sie es in einen anderen Raum oder tippen Sie zum Suchen. Mit `Escape` schließen Sie die Übersicht.

| Tasten | Funktion |
|---|---|
| `Ctrl+Alt+P` | Befehlspalette – geben Sie ein, was Sie tun möchten |
| `Ctrl+Alt+S` | Fensterwechsler – zeigt die zuletzt verwendeten Gruppen und Fenster zuerst |

Alle Tastenkombinationen ändern Sie über das Symbol unter **Tastenkombinationen…**, die Sprache unter **Sprache…**.

## Standardmäßig deaktiviert

Im Menü des Symbols können Sie diese Funktionen aktivieren. Dazu gehören `Alt+Tab` für Gruppen, eine Schaltfläche pro Gruppe in der Taskleiste, Ecken, Ränder und Gesten, automatische Regeln, eigene Räume für jeden Bildschirm, eigene Räume für Vollbild-Apps und der Start mit Windows. [Funktionen und Grenzen](KNOWN-ISSUES.md#standardmäßig-deaktivierte-funktionen)

## Deinstallation

- **Installierte Ausgabe** über **Einstellungen > Apps > Installierte Apps > TabSpace > Deinstallieren** entfernen. Sie werden gefragt, ob auch Ihre Einstellungen gelöscht werden sollen.
- **Portable Ausgabe** – deaktivieren Sie im Menü gegebenenfalls **Mit Windows starten**, beenden Sie TabSpace mit `Ctrl+Alt+Shift+Q` und löschen Sie den Ordner. Er enthält Ihre Einstellungen und Arbeitsprofile im Unterordner `state`. Bewahren Sie bei Bedarf eine Kopie auf.

[Weitere Informationen](INSTALL.md#deinstallation)

## Bei Problemen

Lesen Sie bei nicht sichtbaren Fenstern die [Anleitung zur Wiederherstellung](RECOVERY.md). [Melden Sie das Problem](https://github.com/V1rg1lee/TabSpace/issues/new/choose) mit der letzten Aktion, der Version aus dem Dateinamen und Ihrer Beobachtung. Fügen Sie keine privaten Bildschirmfotos oder Dokumenttitel bei.

Weiter zum [Benutzerhandbuch](USER_GUIDE.md)
