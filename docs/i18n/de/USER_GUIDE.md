<!-- Translation of docs/USER_GUIDE.md, version 64f2028cc31e. The English page prevails. -->
# Benutzerhandbuch

Hier erfahren Sie, wie Sie TabSpace mit Maus und Tastatur bedienen und anpassen. Für den Einstieg gibt es den [Schnellstart](QUICKSTART.md), bei Problemen die [Anleitung zur Wiederherstellung](RECOVERY.md).

**Neu hier?** TabSpace bietet beim ersten Start eine Tour an. Um sie erneut zu starten: Symbol neben der Uhr > **Einstellungen** > **Allgemein** > **Tour starten**.

## Tabs und Gruppen

| Aktion | Wirkung |
|---|---|
| **`Ctrl+Alt+P`** | [Befehlspalette](#befehle-und-tastenkombinationen) öffnen und Aktion oder Ziel eingeben |
| `Ctrl+Alt+G` | Fenster zum Gruppieren auswählen (Pfeiltasten, Space, Enter, Escape)  |
| `Ctrl+A` | Im Auswahlfenster alle gruppierbaren Fenster der Liste auswählen, auch außerhalb des sichtbaren Bereichs. Mit einem Klick oder Space einzelne Fenster abwählen. |
| Auf eine freie Stelle der Tableiste doppelklicken | Gruppe maximieren oder vorherige Größe wiederherstellen |
| Zeiger auf der Maximieren-Schaltfläche der Leiste ruhen lassen | Platz für die ganze Gruppe wählen, aus den Layouts von Windows 11 oder denen von TabSpace. Halten Sie vorher `Shift` gedrückt, erscheinen die jeweils anderen |
| Auf einen Tab klicken, `Ctrl+Alt+→` / `Ctrl+Alt+←` | Tab wechseln |
| Tab ziehen, `Ctrl+Alt+Shift+→` / `←` | Tab innerhalb der Tableiste verschieben |
| Tab auf **anderer Tableiste** ablegen | Tab in diese Gruppe verschieben |
| Tab auf der **Titelleiste eines einzelnen Fensters** ablegen | Neue Gruppe mit diesem Fenster erstellen |
| Tab über dem eigenen Fenster nahe einem Rand halten | Mehrere Tabs gleichzeitig in der [geteilten Ansicht](../../LAYOUTS.md) anzeigen |
| Tab **an anderer Stelle** ablegen | Tab als eigenständiges Fenster in ursprünglicher Größe herauslösen |
| Titelleiste des Fensters oder freien Bereich der Tableiste ziehen | Ganze Gruppe verschieben |
| Gruppe auf anderer Tableiste ablegen | Beide Gruppen zusammenführen |
| Fenster auf einer Tableiste ablegen oder `+` verwenden | Fenster an der Markierung zur Gruppe hinzufügen |
| Beim Ziehen `Escape` drücken oder mit der rechten Maustaste klicken | Ohne Änderung abbrechen |
| Auf den Gruppennamen doppelklicken | Gruppe umbenennen (beim ersten Mal mit der rechten Maustaste auf einen Tab klicken) |
| Mauszeiger auf einem inaktiven Tab ruhen lassen | Vorschau des Fensters anzeigen |
| Pfeil am Ende einer vollen Tableiste, `Ctrl+Alt+↓` | Alle Tabs auflisten. Mit dem Mausrad scrollen Sie durch die Tableiste. |
| `×` oder Klick mit der mittleren Maustaste | App zum Schließen des Fensters auffordern |
| Freien Bereich der Tableiste an den oberen, linken oder rechten Bildschirmrand ziehen | Gruppe maximieren oder an der entsprechenden Bildschirmhälfte andocken |
| `Ctrl`+Klick, `Shift`+Klick | Mehrere Tabs zum gemeinsamen Verschieben, Anheften oder Schließen auswählen |
| Auf einen Tab doppelklicken | Tab benennen |
| Mit der rechten Maustaste auf `+` klicken | App in der Gruppe öffnen |
| Auf `…` klicken | die wichtigsten Aktionen der Gruppe: Fenster lösen, benennen, sortieren, maximieren, auflösen |
| Rechtsklick auf ausgewählte Tabs > *Tabstapel* | Tabs unter einem Namen zusammenfassen: ein [Stapel](../../TABS.md#stacks-tabs-folded-into-one). Klicken Sie auf den Namen, um ihn ein- oder auszuklappen |
| Beim Ziehen einer Datei über einem Tab verweilen | Fenster anzeigen, um die Datei dort abzulegen. Auf dem Tab eines Explorer-Fensters kann die Datei [sofort abgelegt](../../TABS.md#carry-a-file-to-a-tab) werden |
| Mit der rechten Maustaste auf einen Tab klicken | Anheften, einfärben, sortieren, mehrere Fenster schließen, Position und Größe der Tableiste ändern, Gruppe im Vordergrund halten, Räume und weitere Optionen |
| **`Ctrl+Alt+M`** oder Menü des Symbols | [Mission Control](#mission-control) öffnen |
| **`Ctrl+Alt+S`** | [Fensterwechsler](../../INTEGRATION.md) öffnen. Die zuletzt verwendeten Gruppen und Fenster stehen oben. |
| `Ctrl+Alt+↑` oder Menü des Symbols | Räume auflisten |
| Mit der rechten Maustaste auf das Symbol klicken | [Arbeitsprofile und Regeln](../../WORKSPACES.md), Einstellungen, zuletzt aufgelöste Gruppe wiederherstellen |
| **`Ctrl+Alt+Shift+Q`** | **Alles wiederherstellen und beenden** |

**[Ausführliche Anleitung zu Tabs](../../TABS.md)** · [Geteilte Ansicht](../../LAYOUTS.md)

| Vorschau beim Zeigen auf einen Tab | Tab auf einer anderen Tableiste ablegen |
|---|---|
| ![Vorschau eines Tabs im Hintergrund](../../images/preview-dark.png) | ![Ein Tab wird in eine andere Gruppe gezogen. Eine Karte zeigt die Zielposition.](../../images/move-dark.png) |

Beim Ziehen folgt dem Mauszeiger eine kleine Karte. Sie zeigt, was beim Loslassen geschieht. Bis dahin bleibt alles unverändert.

Während Sie eine Gruppe verschieben oder ihre Größe ändern, ist nur das aktive Fenster sichtbar. Die übrigen Fenster warten außerhalb der Bildschirme. Mit einem einzigen Schatten um die Gruppe, wie anfangs eingestellt, bleiben sie dauerhaft dort.

## Begriffe

|  |  |
|---|---|
| **Tab** | Ein Fenster in einer Tableiste |
| **Gruppe** | Fenster unter einer Tableiste, die sich gemeinsam verschieben lassen |
| **Stapel** | Einige Tabs einer Gruppe, unter einem Namen zusammengefasst |
| **Raum** | Der Ort, an dem sich Gruppen und Fenster befinden. Das ist ein virtueller Windows-Desktop oder, mit [dieser Option](../../SCREEN-SPACES.md), einer der Räume, die TabSpace für jeden Bildschirm erstellt. |
| **Arbeitsprofil** | Eine Datei, in der Sie Ihre Anordnung unter einem Namen speichern, um sie [später wiederherzustellen](../../WORKSPACES.md). |

## Mission Control

Mit `Ctrl+Alt+M` sehen Sie alles auf einem Bildschirm. Oben stehen die Räume, darunter die Gruppen im ausgewählten Raum mit ihren Tabs sowie alle Fenster ohne Gruppe. Die Vorschau wird laufend aktualisiert.

![Mission Control mit den Räumen oben, darunter eine Gruppe mit zwei sichtbaren Tabs und ein einzelnes Fenster](../../images/real-mission.png)

| Aktion | Wirkung |
|---|---|
| Tippen | Alle Räume nach App, Titel, Gruppe oder Raum durchsuchen. `Enter` öffnet den ersten Treffer. |
| Pfeiltasten, `Tab`, `Enter` | Raum, Karte oder Tab auswählen und dorthin wechseln |
| Auf einen Raum klicken | Inhalt ansehen, ohne zu wechseln. Ein zweiter Klick wechselt in den Raum. |
| Auf eine Karte oder einen Tab klicken | Zu diesem Fenster in seinem Raum wechseln |
| Gruppe auf einen Raum oder auf `+` ziehen | Gruppe dorthin oder in einen neuen Raum verschieben |
| Tab oder Fenster auf eine Gruppe, ein Fenster, einen Raum oder eine freie Stelle ziehen | Je nach Ziel der Gruppe beitreten, eine Gruppe erstellen, das Fenster verschieben oder die Gruppe verlassen |
| Beim Ziehen über einem Raum verweilen | Karten des Raums als Ablageziele anzeigen |
| Tab innerhalb seiner Karte ziehen, `Ctrl+←` / `Ctrl+→` | Reihenfolge der Tabs ändern |
| Gruppe auf eine andere Gruppe oder auf ein Fenster ziehen | Zusammenführen |
| `Ctrl+S`, `Ctrl+O` | Ausgewählten Raum als [Arbeitsprofil](../../WORKSPACES.md) speichern bzw. Arbeitsprofile öffnen |
| `Ctrl`+Klick, `Shift`+Klick, `Space` | Mehrere Fenster auswählen und gemeinsam ziehen |
| Rechtsklick auf einen Tab, `Shift+F2` | Tabmenü öffnen bzw. Tab benennen |
| `F2`, zweimal `Delete` | Raum oder Gruppe umbenennen bzw. einen leeren, gerade nicht angezeigten Raum entfernen |
| `Escape` | Zuerst das Ziehen abbrechen, dann die Suche leeren und schließlich ohne Änderungen schließen |

| Fenster in einen anderen Raum verschieben | Zwei Gruppen zusammenführen |
|---|---|
| ![Fenster auf dem Weg in einen anderen Raum mit einer Karte, die das Ziel zeigt](../../images/real-mission-drag.png) | ![Eine Gruppe wird auf eine andere gezogen](../../images/mission-control-join-light.png) |

Mission Control öffnet sich auf dem Bildschirm mit dem Mauszeiger. Nach dem Schließen ist keine seiner Funktionen mehr aktiv. Bei Apps, die Bildschirmaufnahmen verbieten, sehen Sie das Symbol anstelle der Vorschau. Die Apps lassen sich wie gewohnt öffnen. Wie Sie Mission Control mit drei Fingern öffnen, erfahren Sie unter [Gesten](../../GESTURES.md).

## Befehle und Tastenkombinationen

- Die Befehlspalette findet Befehle, offene Tabs, Gruppen, Räume und gespeicherte Arbeitsprofile. [Alle Befehle](../../COMMANDS.md).
- Unter **Einstellungen** > **Tastenkombinationen** im Menü des Symbols können Sie jede Kombination ändern oder einem Arbeitsprofil, einem Raum oder einer Gruppe zuweisen. Konflikte sehen Sie vor dem Speichern.
- Unter **Einstellungen** > **Ecken, Ränder und Gesten** legen Sie fest, was die Maus auslöst und welche Apps ausgenommen sind. Anfangs ist alles deaktiviert. [Anleitung](../../INPUTS.md).
- Während TabSpace läuft, können Sie im Terminal oder in einem Skript zum Beispiel `.\tabspace-cli.exe tabs next` ausführen. [Befehlszeile](../../CLI.md).

## Räume

Vier Finger, `Win+Ctrl+arrows` und die Taskansicht funktionieren wie gewohnt. Gruppen und Tableisten wechseln mit. In der Liste wechseln Sie mit Pfeiltasten und Enter, einer Ziffer oder einem Klick in einen Raum. Mit `F2` benennen Sie ihn um, mit der letzten Zeile erstellen Sie einen neuen.

Beim Verschieben behält eine Gruppe ihre Fenster, ihren Namen, ihre Position und den aktiven Tab. Sie bleiben im bisherigen Raum (änderbar über `follow-moved-group`). Verschieben Sie ein Fenster in der Taskansicht an einen anderen Ort, verlässt es die Gruppe. Ein auf allen Desktops sichtbares Fenster kann der Gruppe nicht folgen und verlässt sie ebenfalls.

Nur auf Ihren Wunsch erstellt TabSpace Desktops, benennt sie um oder wechselt zwischen ihnen. Entfernen können Sie einen Desktop nur in Mission Control und nur, wenn er leer ist. Diese Funktionen verwenden undokumentierte Windows-Schnittstellen. Fallen diese durch ein Update aus, können Sie keine Gruppen mehr verschieben oder Desktops erstellen. Tabs funktionieren weiterhin.

Eigene Räume für jeden Bildschirm sind standardmäßig deaktiviert. Mehr dazu unter [Räume pro Bildschirm](../../SCREEN-SPACES.md).

## Einstellungen

Klicken Sie mit der rechten Maustaste auf das Symbol oder bearbeiten Sie `state\settings.txt`. Die Datei wird beim Start eingelesen.

| Schlüssel | Werte | Standard |
|---|---|---|
| `theme` | `system`, `light`, `dark` | `system` |
| `bar` | `normal` (36 px), `compact` (28 px), `icons` | `normal` |
| `bar-side` | `top`, `bottom`, `left`, `right` | `top` |
| `bar-hide` | `never`, `always` (zum Einblenden der Tableiste mit der Maus auf die dünne Linie zeigen) | `never` |
| `bar-width` | Breite der Tableiste links oder rechts, 120 bis 400 | `200` |
| `close-button` | `active`, `hover`, `never` | `active` |
| `new-group-size` | `original`, `maximized` | `original` |
| `new-group-order` | `application`, `chosen` | `application` |
| `one-shadow` | `yes`, `no` | `yes` |
| `group-close-button` | `yes`, `no`: *Schaltfläche „Schließen“* (**Einstellungen** > **Gruppen**) | `yes` |
| `snap-picker` | `windows`, `tabspace`: *Andocklayouts beim Zeigen auf „Maximieren“* | `windows` |
| `folder-drops` | `yes`, `no`: [Dateien auf dem Tab eines Ordners ablegen](../../TABS.md#carry-a-file-to-a-tab) | `yes` |
| `own-sizes` | `yes`: Jeder Tab behält seine eigene Größe, und die Gruppe nimmt die des angezeigten Tabs an; `no` | `no` |
| `regroup` | `applications`, `same-windows`, `no` | `applications` |
| `hotkeys` | `yes`, `no` | `yes` |
| `previews` | `yes`, `no` | `yes` |
| `wrap` | `yes` (nach dem letzten Tab zum ersten wechseln), `no` | `yes` |
| `follow-moved-group` | `yes` (mit der verschobenen Gruppe in den Zielraum wechseln), `no` | `no` |
| `restore-spaces` | `yes` (beim Start Gruppen aus anderen Räumen in ihren ursprünglichen Raum zurückholen), `no` | `no` |
| `mission-control-screen` | `pointer`, `active-window` (Bildschirm, auf dem sich Mission Control öffnet) | `pointer` |
| `animations` | `yes`, `no`. Auch deaktiviert, wenn Windows keine Animationen anzeigt. | `yes` |
| `language` | `en`, `system` oder der Sprachcode einer Datei im Ordner `locales` | `en` |
| `next-tab`, `previous-tab`, `move-tab-right`, `move-tab-left`, `list-tabs`, `new-group`, `spaces`, `mission-control`, `quit` | Tastenkombination wie `Ctrl+Alt+Right` oder `Win+F6` oder der Wert `none` | siehe [oben](#tabs-und-gruppen) |
| `palette` | wie oben | `Ctrl+Alt+P` |
| `recent-tab`, `tab-menu`, `rename-tab`, `pin-tab`, `show-bar` | wie oben | `none` |
| `tab-keys` | z. B. `Ctrl+Win` (mit Ziffer von 1 bis 9 zum entsprechenden Tab wechseln) oder `none` | `none` |
| `color` | `program.exe blue`, eine Zeile pro Programm | keiner |
| `exclude` | Programmname, eine Zeile pro Programm. Diese Programme werden nie gruppiert. | keiner |
| `bar-theme`, `saved-theme`, `snap-layout` | **Einstellungen** > **Designs für die Tableiste**; **Einstellungen** > **Darstellung** > **Eigene Anordnungen** | keiner |
| `switcher`, `alt-tab`, `taskbar-groups` … | siehe [Windows-Integration](../../INTEGRATION.md#in-the-settings-file) | außer Fensterwechsler aus |
| `screen-spaces` … | siehe [Räume pro Bildschirm](../../SCREEN-SPACES.md#in-the-settings-file) | aus |
| `bind`, `corners`, `edges`, `gesture-keys`, `quiet` … | siehe [Eingabe](../../INPUTS.md#in-the-settings-file) | aus |

Windows zeichnet die Vorschau direkt aus dem laufenden Fenster. TabSpace erhält dabei kein Bild und kann daher weder Aufnahmen machen noch Bilder speichern. Bei Fenstern, die Bildschirmaufnahmen verbieten, gibt es keine Vorschau.

Mit `regroup = applications` entsteht die Gruppe auch dann wieder, wenn das ursprüngliche Fenster etwa nach einem Neustart durch ein anderes Fenster desselben Programms ersetzt wurde. `same-windows` berücksichtigt nur noch geöffnete Fenster.

**Umstieg von 0.1.0.** Einstellungen und Gruppen aus `etat\` werden einmalig eingelesen und mit englischen Namen nach `state\` kopiert. Der alte Ordner bleibt erhalten, damit Sie 0.1.0 weiterverwenden können. Siehe [Architektur](../../../ARCHITECTURE.md#data-of-version-010).

## Mit drei Fingern den Tab wechseln

TabSpace ändert keine Windows-Einstellungen. Öffnen Sie selbst **Einstellungen > Bluetooth und Geräte > Touchpad > Erweiterte Gesten**. Zeichnen Sie für das Wischen nach links `Ctrl+Alt+→` und für das Wischen nach rechts `Ctrl+Alt+←` auf. Belassen Sie die Vierfingergesten für den Desktopwechsel in Windows. Eine Anleitung mit den Einschränkungen finden Sie unter [Gesten](../../GESTURES.md).
