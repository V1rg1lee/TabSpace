<!-- Translation of docs/INSTALL.md, version 8cb987653b42. The English page prevails. -->
# Installeren, bijwerken en verwijderen

Beide versies bevatten dezelfde twee programma’s. Ze werken op Windows 11 (64-bits) zonder administratorrechten.

|  | Installatieprogramma | Draagbare versie |
|---|---|---|
| Bestand | `TabSpace-<version>-win-x64-setup.exe` | `TabSpace-<version>-win-x64-portable.zip` |
| Geschikt voor | De meeste mensen | Een USB-stick, even uitproberen of een computer waarop je niets mag installeren |
| Locatie | `%LocalAppData%\Programs\TabSpace` of een map naar keuze | De map waarin je het archief uitpakt |
| Snelkoppelingen en starten met Windows | Keuze tijdens de installatie | Starten met Windows staat in TabSpace onder **Instellingen** > **Algemeen** |
| Instellingen | In de map `state` naast het programma | Hetzelfde |
| Bijwerken | Voer het nieuwe installatieprogramma uit | Vervang de bestanden en behoud `state` |
| Verwijderen | **Instellingen > Apps > Geïnstalleerde apps** | Verwijder de map |

Geen van beide versies is digitaal ondertekend. Windows kan waarschuwen voor een onbekende uitgever. [Dit kun je doen](QUICKSTART.md#2-starten). Schakel hiervoor nooit een beveiligingsfunctie van Windows uit.

## Het installatieprogramma

Het installatieprogramma vraagt eerst naar zijn eigen taal. De taal van TabSpace kies je op een latere pagina.

Kies eerst een map en daarna een begininstelling.

- **Standaard.** Tabbladen, gesplitste weergave, Mission Control en sneltoetsen. `Alt+Tab` en de taakbalk werken zoals in Windows.
- **Uitgebreid.** Alles van Standaard, plus je groepen in `Alt+Tab` en één knop per groep op de taakbalk.

![De pagina van het installatieprogramma waarop je een begininstelling kiest](../../images/installer.png)

Op de volgende pagina kies je elke optie afzonderlijk. Dat geldt voor snelkoppelingen, starten met Windows, `Alt+Tab`, de taakbalk en de experimentele optie [Ruimten per scherm](../../SCREEN-SPACES.md). Die laatste staat bij beide begininstellingen uit. Je kunt later alles wijzigen in de **Instellingen** van TabSpace. Een [eigen Ruimte op volledig scherm](../../SCREEN-SPACES.md) stel je pas in TabSpace in, omdat je daarvoor eerst apps moet kiezen.

Het installatieprogramma voegt geen services of stuurprogramma’s toe, installeert niets voor andere gebruikers en vereist geen herstart.

## Bijwerken

Voer het installatieprogramma van de nieuwe versie uit. Het neemt de map, instellingen, groepen, werkprofielen, taal en opties over zonder er opnieuw naar te vragen. Alleen naar de taal van het installatieprogramma zelf wordt elke keer gevraagd.

Als TabSpace actief is, zet het programma eerst alle vensters terug en sluit het af, net als met `Ctrl+Alt+Shift+Q`. Het installatieprogramma controleert of dit is gelukt. Zo niet, dan **verandert er niets**. TabSpace wordt nooit geforceerd afgesloten. De volgende keer dat je TabSpace start, worden je groepen opnieuw gevormd.

## Verwijderen

Ga naar **Instellingen > Apps > Geïnstalleerde apps > TabSpace > Verwijderen**. TabSpace zet alle vensters terug en sluit af. Als er mogelijk nog een venster buiten beeld staat, stopt de verwijdering en blijven de bestanden voor herstel behouden. Zie [Herstel](RECOVERY.md).

Je instellingen, groepen en werkprofielen blijven bewaard tenzij je ze uitdrukkelijk verwijdert. Bij een nieuwe installatie in dezelfde map worden ze teruggevonden. Bestanden die TabSpace niet zelf heeft gemaakt, worden nooit verwijderd.

## Beide versies op één computer

Er kan maar één exemplaar van TabSpace tegelijk actief zijn, ongeacht de versie. Start je een tweede exemplaar, dan opent het eerste de lijst met vensters die je kunt groeperen.

Het installatieprogramma laat een draagbare versie met de instellingen staan en weigert die te overschrijven. Wil je de instellingen overnemen, sluit TabSpace dan af en kopieer de **map `state`** van de draagbare versie naar de map van de geïnstalleerde versie. Schakel **Starten met Windows** in bij de versie die je blijft gebruiken. Windows bewaart één opstartvermelding voor beide.

## Installeren zonder vragen

| Installatieoptie | Functie |
|---|---|
| `/VERYSILENT /SUPPRESSMSGBOXES` | Installeert zonder venster. Code 0 betekent voltooid. Bij een andere code is er niets gewijzigd. |
| `/DIR="C:\My folder"` | Kiest de installatiemap. |
| `/TASKS="startmenu,desktop,startup,alttab,taskbar,screenspaces"` | Schakelt bij de eerste installatie precies deze opties in. |
| `/LANG=en` | Kiest de taal. |
| `/LOG="file"` | Legt vast wat er is gedaan. Dit bestand bevat paden op je computer. |

Het verwijderprogramma `unins000.exe` in de map van TabSpace accepteert ook de eerste en laatste optie en daarnaast `/REMOVESETTINGS=yes`.
