<!-- Translation of docs/RECOVERY.md, version 56d4efacdf8b. The English page prevails. -->
# Herstel

Om één tabblad te tonen verplaatst TabSpace de andere vensters van de groep tot net buiten beeld. Het blijven gewone vensters van hun apps. Die blijven werken als TabSpace stopt. Een venster buiten beeld zie je pas weer als het wordt teruggezet. TabSpace doet dit bij het afsluiten. Bij een crash neemt een tweede proces, het bewakingsproces, die taak over. Hieronder lees je wat je kunt doen als dat niet genoeg is.

## Probeer dit in deze volgorde

|  | Actie | Resultaat |
|---|---|---|
| 1 | Druk op **`Ctrl+Alt+Shift+Q`**. | Alle vensters gaan terug naar hun plek en TabSpace sluit af. |
| 2 | Pictogram naast de klok > **Alles herstellen en afsluiten** | Hetzelfde resultaat. |
| 3 | Bij een geïnstalleerde versie kies je Startmenu > **Mijn vensters terugzetten (TabSpace)**. Je kunt ook dubbelklikken op **`restore-windows.cmd`** in de programmamap of `.\tabspace.exe restore` uitvoeren. | Hetzelfde resultaat, van buitenaf. Als TabSpace niet meer actief is of niet binnen drie seconden reageert, worden de vensters teruggezet aan de hand van het herstellogboek. |
| 4 | Beëindig `tabspace.exe` in Taakbeheer (`Ctrl+Shift+Esc`). | Het bewakingsproces zet de vensters binnen enkele seconden terug. |
| 5 | Start `tabspace.exe` opnieuw en sluit het programma daarna af. | Bij het starten herstelt TabSpace wat na een onverwachte afsluiting buiten beeld is gebleven. |

Ontbreken alleen vensters uit andere Ruimten van een scherm, kies dan via het pictogram **Alle vensters van alle Ruimten tonen**. TabSpace blijft actief.

## Een venster is nog steeds buiten beeld

Gebruik alleen Windows, zonder TabSpace.

1. Ga met `Alt+Tab` naar het venster of klik op de bijbehorende taakbalkknop.
2. Met `Win+Shift+←` of `Win+Shift+→` verplaats je het actieve venster naar een ander scherm. Met `Win+↑` maximaliseer je het.
3. Met `Win+Tab` zie je of het op een ander bureaublad staat.

Een app waarvan het proces is beëindigd, staat niet meer op de taakbalk. De app is zelf afgesloten. TabSpace sluit een venster alleen op jouw verzoek.

## Na een herstart van de computer

De oude vensters zijn zoals gewoonlijk verdwenen. Zodra dezelfde apps openstaan, worden de groepen opnieuw gevormd. Wil je dat niet, zet dan `regroup = no` in `state\settings.txt`.

## Het installeren of verwijderen is gestopt

Er verandert niets totdat TabSpace is afgesloten en alle vensters zijn teruggezet. De melding geeft aan wat er nog moet gebeuren.

1. **TabSpace is nog actief.** Volg stap 1, 2 en 4 hierboven en probeer het opnieuw.
2. **Mogelijk staan niet alle vensters weer op hun plek.** Volg stap 3 of 5 en probeer het opnieuw. Komt de melding terug, controleer je vensters dan zoals hierboven beschreven. Zijn ze er allemaal, geef `state\journal.txt` dan een andere naam en probeer het opnieuw.

Verwijder de map van TabSpace niet zolang er een venster buiten beeld staat. De bestanden voor herstel staan erin.

## Instellingen die het starten verhinderen

1. Sluit TabSpace af.
2. Geef de map `state` naast `tabspace.exe` een andere naam. De volgende keer dat je TabSpace start, maakt het een nieuwe map met de standaardinstellingen.
3. De oude map bevat je groepen, regels en werkprofielen (`state\profiles`). Kopieer terug wat je nodig hebt.

Een beschadigde regel in de instellingen of een taalbestand wordt overgeslagen en verhindert niet dat TabSpace start.

## Windows weer alles laten regelen

| Optie die standaard uitstaat | Zo schakel je die uit |
|---|---|
| Alt+Tab opent de vensterwisselaar, groepen op de taakbalk | Pictogram > **Instellingen** > **Vensterwisselaar en Windows** > **Windows weer alles laten regelen** |
| Elk scherm heeft eigen Ruimten | Pictogram > **Instellingen** > **Ruimten** |
| Hoeken, randen en gebaren | Pictogram > **Instellingen** > **Hoeken, randen en gebaren** |
| Starten met Windows | Pictogram > **Instellingen** > **Algemeen** > **Starten met Windows** |

## Een probleem melden

[Maak een melding](https://github.com/V1rg1lee/TabSpace/issues/new/choose) met je laatste handeling en de versie. Het bestand `state\diagnostic.log` kan helpen. Het bevat programmanamen, posities en tijdstippen, maar geen titels. **Lees het voordat je het verstuurt** en stuur de rest van de map `state` niet mee.

## Wat is getest

Het programma is geforceerd afgesloten tijdens het slepen, bij het wisselen van bureaublad, op volledig scherm en tijdens het herstellen van een werkprofiel. Ook getest zijn het vlak na elkaar beëindigen van beide processen, een gesimuleerde schermontkoppeling en beschadigde herstellogboeken. Dit gebeurde met testvensters op één computer. Als TabSpace **en** het bewakingsproces op precies hetzelfde moment stoppen, keren de vensters pas terug na stap 3 of 5.
