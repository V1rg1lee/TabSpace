<!-- Translation of docs/QUICKSTART.md, version a413ebbe21b1. The English page prevails. -->
# Snelstartgids

In tien minuten van de download naar je eerste groep. Je hoeft niet te kunnen programmeren.

## Wat je nodig hebt

- **Windows 11 (64-bits)** met een Intel- of AMD-processor. Windows 10 en ARM zijn niet getest.
- Verder niets. Je hebt geen administratorrechten, Visual C++-pakket of account nodig.

TabSpace is een **alfaversie die op één computer is getest**. Sla je werk op voordat je het programma voor het eerst probeert en lees de [bekende problemen](KNOWN-ISSUES.md).

## 1. Downloaden

<!-- before the release -->
> **Nog niet gepubliceerd.** De eerste versie komt op de pagina hieronder. Tot die tijd kun je TabSpace alleen [zelf bouwen met de broncode](README.md#downloaden).
<!-- end -->

1. Open de [releasepagina](https://github.com/V1rg1lee/TabSpace/releases). Dit is de enige plek waar het project bestanden publiceert. Download `SHA256SUMS.txt` en een van de volgende bestanden. Beide bevatten dezelfde programma’s.
   - `TabSpace-<version>-win-x64-setup.exe` is het **installatieprogramma**, geschikt voor de meeste mensen.
   - `TabSpace-<version>-win-x64-portable.zip` is de **draagbare versie**. Die installeert niets. [Welke kies ik?](INSTALL.md)
2. **Controleer het bestand.** Klik in de downloadmap met de rechtermuisknop op een lege plek, kies **Openen in Terminal** en voer de volgende opdracht uit.

   ```powershell
   Get-FileHash .\TabSpace-*
   ```

   De uitkomst moet overeenkomen met de waarde in `SHA256SUMS.txt`. Hoofdletters maken niet uit. Verwijder het bestand als de waarden verschillen.
3. Alleen voor de draagbare versie. Klik met de rechtermuisknop op het archief, kies **Alles uitpakken…** en gebruik een eigen map zoals `Documents\TabSpace`. Vermijd `Program Files`, want TabSpace slaat de instellingen op bij het programma.

## 2. Starten

- **Installatieprogramma.** Dubbelklik erop en volg de aanwijzingen. Laat bij twijfel **Standaard** geselecteerd. Je kunt later alles wijzigen.
- **Draagbare versie.** Dubbelklik op `tabspace.exe` in de uitgepakte map.

Naast de klok verschijnt een pictogram, soms achter het pijltje `^`. Sleep het daarvandaan om het in beeld te houden.

**Windows kan waarschuwen voor een onbekende uitgever** omdat het programma niet digitaal is ondertekend. Klopte de bestandscontrole hierboven, kies dan **Meer informatie** en vervolgens **Toch uitvoeren**. Blokkeert je computer het programma zonder je die keuze te geven, bijvoorbeeld door Smart App Control of bedrijfsbeleid, dan kun je TabSpace daar niet gebruiken. Schakel hiervoor geen Windows-beveiliging uit.

## 3. Weet hoe je afsluit

| Doel | Werkwijze |
|---|---|
| Alle vensters terugzetten en afsluiten | **`Ctrl+Alt+Shift+Q`** of pictogram > **Alles herstellen en afsluiten** |
| Hetzelfde als niets meer reageert | Startmenu > **Mijn vensters terugzetten (TabSpace)** of `restore-windows.cmd` naast `tabspace.exe` |

Je apps blijven in beide gevallen open. Lees meer over [herstel](RECOVERY.md).

## 4. Een groep maken

1. Open twee of drie vensters, bijvoorbeeld een browser, een map en een tekstdocument.
2. Druk op **`Ctrl+Alt+G`**. Kies de vensters met de pijltoetsen en Space en druk op Enter.
3. Boven de vensters verschijnt een balk met voor elk venster een tabblad. Klik op een tabblad of druk op `Ctrl+Alt+→` en `Ctrl+Alt+←`.

Versleep de groep aan de balk. Alle vensters bewegen mee. Probeer ook het volgende.

| Doel | Werkwijze |
|---|---|
| Een venster toevoegen | Sleep het venster aan de titelbalk naar de tabbladbalk. |
| Een venster uit de groep halen | Sleep het tabblad van de balk af. |
| Twee vensters tegelijk zien | Sleep een tabblad boven het eigen venster naar een zijkant. Wacht tot het vak blauw wordt en laat los voor de [gesplitste weergave](../../LAYOUTS.md). |
| Meer opties zien | Klik met de rechtermuisknop op een tabblad. |

![Een terminal wordt op de balk van een groep gezet. Een kaartje wijst de plek aan.](../../images/real-tabs.png)

## 5. Alles overzien

Druk op **`Ctrl+Alt+M`** voor Mission Control. Bovenaan staan je Ruimten, daaronder de groepen en vensters. Klik om ergens naartoe te gaan, sleep een item naar een andere Ruimte of typ om te zoeken. Sluit met `Escape`.

| Toetsen | Functie |
|---|---|
| `Ctrl+Alt+P` | Opdrachtpalet. Typ wat je wilt doen. |
| `Ctrl+Alt+S` | Vensterwisselaar. Groepen en vensters, met de laatst gebruikte vooraan. |

Via het pictogram > **Sneltoetsen…** kun je elke sneltoets aanpassen. Kies **Taal…** om de taal te wijzigen.

## Standaard uitgeschakeld

In het menu van het pictogram kun je `Alt+Tab` per groep, één taakbalkknop per groep, hoeken, randen, gebaren, automatische regels, Ruimten per scherm, een eigen Ruimte op volledig scherm en starten met Windows inschakelen. [Functies en beperkingen](KNOWN-ISSUES.md#standaard-uitgeschakeld)

## Verwijderen

- **Geïnstalleerd.** Ga in Windows naar **Instellingen > Apps > Geïnstalleerde apps > TabSpace > Verwijderen**. Je krijgt de vraag of je ook de instellingen wilt verwijderen.
- **Draagbaar.** Zet **Starten met Windows** in het menu uit als je het had ingeschakeld. Sluit af met `Ctrl+Alt+Shift+Q`. Wil je TabSpace later weer gebruiken, maak dan een kopie van de submap `state` met je instellingen en werkprofielen. Verwijder daarna de programmamap.

[Meer informatie](INSTALL.md#verwijderen)

## Als er iets misgaat

Lees [Herstel](RECOVERY.md) als er vensters buiten beeld staan. [Meld het probleem](https://github.com/V1rg1lee/TabSpace/issues/new/choose) daarna met je laatste handeling, de versie uit de bestandsnaam en wat je zag. Stuur geen persoonlijke schermafbeeldingen of documenttitels mee.

Lees verder in de [gebruikershandleiding](USER_GUIDE.md).
