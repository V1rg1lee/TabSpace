<!-- Translation of docs/RECOVERY.md, version 56d4efacdf8b. The English page prevails. -->
# Wiederherstellung

Um einen Tab anzuzeigen, verschiebt TabSpace die anderen Fenster der Gruppe knapp aus dem sichtbaren Bereich. Sie bleiben gewöhnliche Fenster ihrer Apps. Diese laufen auch weiter, wenn TabSpace stoppt. Ein Fenster außerhalb des Bildschirms wird aber erst wieder sichtbar, wenn es zurückgeholt wird. Beim Beenden holt TabSpace die Fenster zurück. Bei einem Absturz übernimmt das ein separater Überwachungsprozess. Falls das nicht ausreicht, helfen die folgenden Schritte.

## Gehen Sie in dieser Reihenfolge vor

|  | Aktion | Ergebnis |
|---|---|---|
| 1 | **`Ctrl+Alt+Shift+Q`** | Alle Fenster kehren an ihren Platz zurück und TabSpace beendet sich. |
| 2 | Symbol neben der Uhr > **Alles wiederherstellen und beenden** | Dasselbe Ergebnis. |
| 3 | Bei installierter Ausgabe Startmenü > **Fenster wiederherstellen (TabSpace)** wählen, im Programmordner auf **`restore-windows.cmd`** doppelklicken oder `.\tabspace.exe restore` ausführen | Derselbe Vorgang von außen. Läuft TabSpace nicht mehr oder antwortet es nicht innerhalb von drei Sekunden, werden die Fenster anhand des Wiederherstellungsprotokolls zurückgeholt. |
| 4 | `tabspace.exe` im Task-Manager (`Ctrl+Shift+Esc`) beenden | Der Überwachungsprozess stellt die Fenster innerhalb weniger Sekunden wieder her. |
| 5 | `tabspace.exe` erneut starten und dann beenden | Beim Start kommen die Fenster zurück, die nach einem unerwarteten Ende außerhalb des sichtbaren Bereichs geblieben sind. |

Fehlen nur Fenster aus anderen Räumen eines Bildschirms, wählen Sie am Symbol **Alle Fenster aller Räume anzeigen**. TabSpace läuft weiter.

## Ein Fenster ist weiterhin nicht sichtbar

Versuchen Sie es mit den Mitteln von Windows, ohne TabSpace.

1. Wechseln Sie mit `Alt+Tab` zum Fenster oder klicken Sie auf seine Schaltfläche in der Taskleiste.
2. Mit `Win+Shift+←` oder `Win+Shift+→` verschieben Sie das aktive Fenster auf einen anderen Bildschirm. Mit `Win+↑` maximieren Sie es.
3. Mit `Win+Tab` sehen Sie, ob es auf einem anderen Desktop liegt.

Ist der Prozess der App beendet und die App aus der Taskleiste verschwunden, hat sie sich selbst geschlossen. TabSpace schließt Fenster nur auf Ihre Anweisung.

## Nach einem Neustart des Computers

Die bisherigen Fenster sind wie gewohnt geschlossen. Sobald dieselben Apps geöffnet sind, entstehen die Gruppen erneut. Um das zu verhindern, tragen Sie `regroup = no` in `state\settings.txt` ein.

## Installation oder Deinstallation abgebrochen

Erst wenn TabSpace beendet ist und alle Fenster wieder da sind, werden Änderungen vorgenommen. Die Meldung sagt Ihnen, welche Bedingung noch nicht erfüllt ist.

1. **TabSpace läuft noch.** Versuchen Sie die Schritte 1, 2 und 4 oben und starten Sie den Vorgang erneut.
2. **Einige Fenster sind möglicherweise noch nicht an ihrem Platz.** Versuchen Sie Schritt 3 oder 5 und starten Sie den Vorgang erneut. Erscheint die Meldung wieder, prüfen Sie Ihre Fenster wie oben beschrieben. Sind alle da, benennen Sie `state\journal.txt` um und versuchen Sie es erneut.

Löschen Sie den TabSpace-Ordner nicht, solange ein Fenster fehlt. Dort liegen die Dateien, die Sie zum Zurückholen brauchen.

## Wenn Einstellungen den Start verhindern

1. Beenden Sie TabSpace.
2. Benennen Sie den Ordner `state` neben `tabspace.exe` um. Beim nächsten Start entsteht ein neuer Ordner mit den Standardeinstellungen.
3. Der alte Ordner enthält weiterhin Ihre Gruppen, Regeln und Arbeitsprofile (`state\profiles`). Kopieren Sie zurück, was Sie brauchen.

Fehlerhafte Zeilen in den Einstellungen oder in einer Sprachdatei werden ignoriert und verhindern den Start nicht.

## Windows-Standard wiederherstellen

| Standardmäßig deaktivierte Option | Hier ausschalten |
|---|---|
| Alt+Tab öffnet den Fensterwechsler, Gruppen in der Taskleiste | Symbol > **Einstellungen** > **Fensterwechsler und Windows** > **Windows-Standard wiederherstellen** |
| Eigene Räume für jeden Bildschirm | Symbol > **Einstellungen** > **Räume** |
| Ecken, Ränder und Gesten | Symbol > **Einstellungen** > **Ecken, Ränder und Gesten** |
| Mit Windows starten | Symbol > **Einstellungen** > **Allgemein** > **Mit Windows starten** |

## Problem melden

[Erstellen Sie einen Fehlerbericht](https://github.com/V1rg1lee/TabSpace/issues/new/choose) mit Ihrer letzten Aktion und der Version. Hilfreich ist `state\diagnostic.log` mit Programmnamen, Positionen und Uhrzeiten. Titel sind nicht enthalten. **Lesen Sie die Datei vor dem Versenden** und senden Sie keine weiteren Dateien aus dem Ordner `state`.

## Bisherige Tests

Auf einem Computer mit Testfenstern wurden folgende Fälle geprüft. TabSpace wurde beim Ziehen, beim Desktopwechsel, im Vollbild und beim Wiederherstellen eines Arbeitsprofils zwangsweise beendet. Außerdem wurden beide Prozesse nacheinander beendet, ein Bildschirmverlust simuliert und beschädigte Protokolle getestet. Enden TabSpace **und** der Überwachungsprozess gleichzeitig, kehren die Fenster erst mit Schritt 3 oder 5 zurück.
