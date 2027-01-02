<!-- Translation of docs/KNOWN-ISSUES.md, version fe40c7fc5755. The English page prevails. -->
# Bekannte Probleme in 0.6.1-alpha.5

Diese Alphaversion wird erst von wenigen Personen genutzt und wurde auf **einem Computer** getestet (Windows 11 Build 26300, zwei Bildschirme mit 120 und 96 dpi). Merken Sie sich die [Schritte zur Wiederherstellung](RECOVERY.md) und speichern Sie Ihre Arbeit wie gewohnt.

## Mögliche Probleme

|  |  |
|---|---|
| Fehlende Signatur | Weder das Installationsprogramm noch TabSpace verfügen über ein Zertifikat. SmartScreen kann beim ersten Start warnen, Smart App Control kann den Start verhindern. |
| Installationsprogramm | Mit Testfenstern auf GitHub-Rechnern (Windows Server 2025, ein Bildschirm) geprüft und von einer Person unter Windows 11 manuell getestet. |
| Windows 10, ARM und andere Builds von Windows 11 | Nicht getestet. |
| Mehrere Bildschirme | Nur mit 120 und 96 dpi. Die Neuerungen aus 0.6.1-alpha.4 und alpha.5 wurden auf einem Bildschirm ausprobiert. |
| Echter Windows-Neustart mit anschließender Wiederherstellung der Gruppen | Einmal erfolgreich beobachtet: Nach dem Neustart wurden die Apps geöffnet und ihre Gruppe war wieder da. Nicht wiederholt. Der Start von TabSpace mit Windows wurde nicht getestet. |
| Gruppe minimieren | Funktioniert im täglichen Einsatz auf einem Computer. Die letzte Korrektur ist wahrscheinlich, aber nicht sicher. |
| Windows-Update | Das Verschieben von Gruppen in andere Räume nutzt undokumentierte Windows-Funktionen. Bei Änderungen kann es ausfallen. Tabs funktionieren weiterhin. |
| TabSpace und Überwachungsprozess enden gleichzeitig | Fenster können bis zur Ausführung von `restore-windows.cmd` oder bis zum nächsten Start außerhalb des sichtbaren Bereichs bleiben. |
| Unmittelbar nach dem Öffnen des Startmenüs | Ein Klick auf einen Tab innerhalb der ersten Zehntelsekunde kann beim Menü landen. |
| Ein einziger Schatten (anfangs aktiv), Tabs mit eigener Größe | Nur mit Testfenstern auf einem Bildschirm getestet. Nicht angezeigte Tabs warten außerhalb der Bildschirme: Schließt die Taskleiste oder die Anwendung selbst dort einen Tab, öffnet sich die Anwendung beim nächsten Mal möglicherweise außer Sicht. Schließen Sie ihn stattdessen über die Tableiste |
| Absturz von TabSpace, während jeder Bildschirm eigene Spaces hat | Der Test gelang nur in 2 von 5 Durchläufen, Ursache unbekannt, und wurde seither nicht wiederholt: Er braucht zwei Bildschirme. Bleibt ein Fenster verschwunden, hilft die [Anleitung zur Wiederherstellung](RECOVERY.md) |
| App über `+` in einer Gruppe öffnen | Bei einem Test öffnete sich das Fenster einmal außerhalb der Gruppe. Ursache unbekannt. |
| Tableiste reagiert 0,2 s verzögert | Einmal beobachtet, seither nicht mehr. Ursache unbekannt. |
| Schnelle Größenänderung in der geteilten Ansicht mit vier oder mehr Teilfenstern | An den Trennlinien ist kurz der Hintergrund zu sehen (in 13 % der Bilder bei vier Teilfenstern, in 32 % bei acht). Bei Apps mit langsamer Bildschirmausgabe entstehen leere Flächen. |
| Dateien, die auf dem Tab eines Ordners abgelegt werden | Nur mit dem Datei-Explorer eines einzigen Computers ausprobiert. Wird kein Ordner gefunden, geschieht nichts und die Dateien bleiben, wo sie sind. |
| Verschachtelte Teilfenster, Stapel, Bedingungen der Regeln, Gesten aus mehreren Bewegungen | Nur mit Testfenstern auf einem einzigen Bildschirm ausprobiert. |
| Spiele im Vollbild | Bleiben unberührt. Spiele mit Anti-Cheat-Schutz wurden nicht getestet. |
| Browser im Vollbild mit eigenem Raum | Nicht mit Chrome, Edge oder Firefox getestet. Mit einem Video in VS Code getestet. |
| Windows-Sprachausgabe und andere Screenreader | Die Tableiste wird als ein Text vorgelesen, in Mission Control nur das ausgewählte Element. |

## Standardmäßig deaktivierte Funktionen

Diese Funktionen ändern das Verhalten von Windows oder wurden weniger ausgiebig getestet. Sie bleiben aus, bis Sie sie aktivieren. Sie können [jede einzeln wieder abschalten](RECOVERY.md#windows-standard-wiederherstellen).

- **Räume pro Bildschirm** und **eigene Räume für Vollbild-Apps** sind experimentell. Da Windows solche Räume nicht anbietet, bildet TabSpace sie durch Verschieben der Fenster aus dem sichtbaren Bereich nach. Die Taskleiste und Alt+Tab von Windows zeigen weiterhin alle Fenster. Das Trennen eines Bildschirms wurde nur simuliert, das Kabel blieb angeschlossen.
- **Virtuelle Maschinen** erkennt TabSpace am Programmnamen. **Tests mit echten VirtualBox-, VMware-, Hyper-V- oder Remotesitzungen stehen aus.**
- **Alt+Tab** über TabSpace und **eine Schaltfläche pro Gruppe** in der Taskleiste.
- Ecken, Ränder, Gesten, automatische Regeln und Start mit Windows.
- **Jeder Tab behält seine eigene Größe**.

## Anfangs aktiviert, aber wenig erprobt

- **Andocklayouts beim Zeigen auf „Maximieren“**: Die Layouts von Windows 11 sind experimentell. Die von TabSpace wählen Sie unter **Einstellungen** > **Darstellung**.
- **Nur einen Schatten um eine Gruppe zeigen**, **Dateien auf dem Tab eines Ordners ablegen**: **Einstellungen** > **Gruppen**.

## Bewusste Grenzen

- **Als Administrator ausgeführte Apps**: Windows erlaubt TabSpace nicht, ihre Fenster zu verschieben. Sie bleiben daher ausgenommen.
- Snap Assist von Windows bietet auch die anderen Tabs der Gruppe an.
- Ein Arbeitsprofil kann zwei Fenster desselben Browsers nicht unterscheiden. Darauf werden Sie vorher hingewiesen.

## Sprachen

Die Benutzeroberfläche gibt es auf Englisch und in zwanzig Übersetzungen. Programme haben sie geprüft, und ihre Darstellung wurde auf einem Computer angesehen. **Muttersprachler haben sie jedoch noch nicht gelesen.** [Korrekturen sind willkommen](../../../TRANSLATING.md). Tastennamen bleiben auf Englisch. Auf Arabisch ist die Oberfläche von rechts nach links angeordnet. Das wurde nur mit Testfenstern und ohne arabische Tastatur ausprobiert.

## Weitere Informationen

[Kompatibilität nach App](../../COMPATIBILITY.md) · [Status und Prioritäten](../../STATUS.md) · [Messwerte](../../BENCHMARKS.md)
