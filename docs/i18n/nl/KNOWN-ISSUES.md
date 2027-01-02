<!-- Translation of docs/KNOWN-ISSUES.md, version fe40c7fc5755. The English page prevails. -->
# Bekende problemen in 0.6.1-alpha.5

Dit is een alfaversie met nog weinig gebruikers. Deze versie is getest op **één computer** (Windows 11 build 26300, twee schermen met 120 en 96 dpi). Onthoud [hoe je je vensters terughaalt](RECOVERY.md) en sla je werk zoals gewoonlijk op.

## Wat er mis kan gaan

|  |  |
|---|---|
| Niet-ondertekend programma | Het installatieprogramma en TabSpace zelf hebben geen certificaat. SmartScreen kan bij de eerste start waarschuwen en Smart App Control kan beide programma’s blokkeren. |
| Installatieprogramma | Gecontroleerd met testvensters op computers van GitHub (Windows Server 2025, één scherm). Door één persoon handmatig getest op Windows 11. |
| Windows 10, ARM en andere builds van Windows 11 | Niet getest. |
| Meerdere schermen | Alleen 120 en 96 dpi. Wat nieuw is in 0.6.1-alpha.4 en alpha.5 is op één scherm geprobeerd. |
| Groepen opnieuw vormen na een echte herstart van Windows | Eén keer zien werken: na de herstart werden de apps geopend en kwam hun groep terug. Niet herhaald. Het starten van TabSpace met Windows is niet getest. |
| Een groep minimaliseren | Werkt in het dagelijks gebruik op één computer. De laatste correctie is waarschijnlijk, niet zeker. |
| Een update van Windows | Voor het verplaatsen van groepen naar een andere Ruimte gebruikt TabSpace ongedocumenteerde onderdelen van Windows. Na een wijziging kan het verplaatsen van groepen mislukken. Tabbladen blijven werken. |
| TabSpace en het bewakingsproces stoppen op precies hetzelfde moment | Vensters kunnen buiten beeld blijven totdat je `restore-windows.cmd` uitvoert of TabSpace opnieuw start. |
| Meteen na het openen van het startmenu | Klik je binnen een tiende seconde op een tabblad, dan kan die klik bij het menu terechtkomen. |
| Eén schaduw (in het begin aan), tabbladen met een eigen grootte | Getest met testvensters, op één scherm. Tabbladen die niet worden getoond, wachten buiten de schermen: sluit de taakbalk of de toepassing zelf er daar een, dan kan de toepassing de volgende keer buiten beeld openen. Sluit het liever via de tabbalk |
| Crash van TabSpace terwijl elk scherm eigen Spaces heeft | De test slaagde maar 2 van de 5 keer, oorzaak onbekend, en is sindsdien niet herhaald: er zijn twee schermen voor nodig. Blijft een venster uit beeld, volg dan de [herstelgids](RECOVERY.md) |
| Via `+` een app openen in een groep | Tijdens een test ging het venster één keer buiten de groep open. De oorzaak is onbekend. |
| Tabbladbalk 0,2 seconde te laat | Eén keer gezien en daarna niet meer. De oorzaak is onbekend. |
| Snel de grootte wijzigen in gesplitste weergave met vier of meer deelvensters | Bij de scheidingslijnen is heel even de achtergrond zichtbaar (in 13% van de beelden bij vier deelvensters, in 32% bij acht). Bij apps die het beeld langzaam verversen, zie je lege vlakken. |
| Bestanden loslaten op het tabblad van een map | Alleen geprobeerd met Verkenner op één computer. Als er geen map wordt gevonden, gebeurt er niets en blijven de bestanden waar ze zijn. |
| Deelvensters in deelvensters, stapels, voorwaarden van regels, gebaren van meerdere bewegingen | Alleen geprobeerd met testvensters, op één scherm. |
| Een game op volledig scherm | TabSpace grijpt niet in. Games met anticheatsoftware zijn niet getest. |
| Browser op volledig scherm met een eigen Ruimte | Niet geprobeerd met Chrome, Edge of Firefox. Wel met een video in VS Code. |
| Verteller en andere schermlezers | De balk wordt als één tekst voorgelezen. In Mission Control wordt alleen het geselecteerde onderdeel voorgelezen. |

## Standaard uitgeschakeld

Deze functies veranderen hoe Windows werkt of zijn minder uitgebreid getest. Je moet ze zelf inschakelen en [je kunt ze elk weer uitschakelen](RECOVERY.md#windows-weer-alles-laten-regelen).

- **Ruimten per scherm** en **eigen Ruimten op volledig scherm** zijn experimenteel. Windows biedt deze functies niet. TabSpace bootst ze na door vensters buiten beeld te zetten. De taakbalk en Alt+Tab van Windows tonen nog steeds alle vensters. Het loskoppelen van een scherm is alleen gesimuleerd, niet fysiek getest.
- **Virtuele machines** worden herkend aan de programmanaam. **Er is niet getest met echte sessies van VirtualBox, VMware of Hyper-V of met een externe sessie.**
- **Alt+Tab** via TabSpace en **één knop per groep** op de taakbalk.
- Hoeken, randen, gebaren, automatische regels en starten met Windows.
- **Elk tabblad behoudt zijn eigen grootte**.

## In het begin aan, maar weinig geprobeerd

- **Indelingen bij aanwijzen van Maximaliseren**: die van Windows 11 zijn experimenteel. Die van TabSpace kies je in **Instellingen** > **Uiterlijk**.
- **Eén schaduw rond een groep houden**, **Bestanden loslaten op het tabblad van een map**: **Instellingen** > **Groepen**.

## Bewuste beperkingen

- **Apps die als administrator worden uitgevoerd**: Windows laat TabSpace deze vensters niet verplaatsen. Ze worden overgeslagen.
- Snap Assist van Windows toont ook de andere tabbladen van de groep.
- Een werkprofiel kan twee vensters van dezelfde browser niet uit elkaar houden. Dat wordt vooraf gemeld.

## Talen

De interface is er in het Engels en in twintig vertalingen. Programma's hebben ze gecontroleerd en ze zijn op één computer bekeken, maar **nog geen moedertaalspreker heeft ze gelezen**. [Verbeteringen zijn welkom](../../../TRANSLATING.md). De namen van de toetsen blijven Engels. In het Arabisch staat de interface van rechts naar links; dat is alleen met testvensters geprobeerd, zonder Arabisch toetsenbord.

## Meer informatie

[Compatibiliteit per app](../../COMPATIBILITY.md) · [Status en prioriteiten](../../STATUS.md) · [Metingen](../../BENCHMARKS.md)
