<!-- Translation of README.md, version 9eb4f4b36dab. The English page prevails. -->
<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../images/readme/nl-dark.svg">
  <img src="../../images/readme/nl-light.svg" width="100%" alt="TabSpace — Tabbladen voor je Windows-apps.">
</picture></p>

<p align="center"><strong>Groepeer verschillende apps op één tabbladbalk, splits de weergave en verplaats de vensters samen.</strong><br>
Gratis en open source · Windows 11 x64 · Geen beheerdersrechten, geen account en geen telemetrie.</p>

<p align="center">
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-setup.exe"><img src="../../images/readme/nl-exe.svg" alt="Installatieprogramma (.exe)"></a>
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-portable.zip"><img src="../../images/readme/nl-zip.svg" alt="Draagbare versie (.zip)"></a>
</p>

<p align="center"><strong>Status: alfa · Niet-ondertekende bestanden</strong> · <a href="https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.5">Versie-informatie (v0.6.1-alpha.5)</a> · <a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
<a href="QUICKSTART.md#wat-je-nodig-hebt"><img src="https://img.shields.io/badge/Windows%2011-x64-4257C9" alt="Windows 11 x64"></a>
<a href="../../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/Rust-475569?logo=rust" alt="Geschreven in Rust"></a>
<a href="../../../LICENSE"><img src="https://img.shields.io/badge/MIT-147D72" alt="MIT"></a>
<a href="https://github.com/V1rg1lee/TabSpace"><img src="https://img.shields.io/github/stars/V1rg1lee/TabSpace?style=flat&amp;label=%E2%98%85&amp;logo=github" alt="GitHub ★"></a><br>
Bevalt TabSpace je? Steun de ontwikkeling met een ster op GitHub.</p>

---

<p align="center"><a href="#wat-je-ermee-kunt">Functies</a> · <a href="#downloaden">Downloaden</a> · <a href="QUICKSTART.md">Snelstartgids</a> · <a href="USER_GUIDE.md">Gebruikershandleiding</a> · <a href="KNOWN-ISSUES.md">Bekende problemen</a> · <a href="#verder-lezen">Alle handleidingen</a></p>

<details>
<summary>🌐 Lezen in 21 talen</summary>

<!-- languages: links to the translated README that exist, and nothing else. The translations do not follow this part. -->
<p align="center"><a href="../../../README.md">English</a> · <a href="../fr/README.md">Français</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../de/README.md">Deutsch</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ko/README.md">한국어</a> · Nederlands · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ru/README.md">Русский</a> · <a href="../pl/README.md">Polski</a> · <a href="../tr/README.md">Türkçe</a> · <a href="../it/README.md">Italiano</a> · <a href="../vi/README.md">Tiếng Việt</a> · <a href="../id/README.md">Bahasa Indonesia</a> · <a href="../uk/README.md">Українська</a> · <a href="../th/README.md">ไทย</a> · <a href="../hi/README.md">हिन्दी</a> · <a href="../cs/README.md">Čeština</a> · <a href="../ar/README.md">العربية</a></p>
<!-- end of the languages -->

</details>

<p align="center"><a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><img src="../../images/readme/demo.svg" width="100%" alt="Bekijk de volledige demo — Mission Control (2:06)"></a><br>
<a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><strong>Bekijk de volledige demo</strong></a> · <em>Geanimeerde presentatie, met geluid.</em></p>

Tien vensters open en altijd het verkeerde vooraan? TabSpace zet vensters die bij elkaar horen onder één tabbladbalk, **ook als ze uit verschillende apps komen**. Verplaats je editor, terminal en documentatie samen, pas de grootte van de hele groep aan of ga ermee naar een andere Ruimte. Zoek een venster op naam of bekijk alles op één scherm.

- **Je vensters blijven gewone vensters.** TabSpace voegt er geen code aan toe, koppelt ze niet aan een ander programma en draait zonder administratorrechten. Sluit TabSpace af en alle vensters gaan terug naar hun plek.
- **Het programma is licht.** Eén Rust-programma van 2 MB, ongeveer 7 MB privégeheugen met één groep en geen meetbare activiteit in rust. [Meetresultaten](#geheugengebruik-en-reactietijd).
- **Alles blijft op je computer.** Geen administratorrechten, account, netwerkcode of telemetrie. De draagbare versie hoef je niet te installeren.

> **Alfaversie.** Alleen op één computer getest. Onthoud eerst hoe je afsluit. Met **`Ctrl+Alt+Shift+Q`** zet je elk venster terug en sluit je TabSpace af. Lees daarna de [bekende problemen](KNOWN-ISSUES.md).

## Downloaden

Je hebt Windows 11 (64-bits) nodig. Administratorrechten en extra onderdelen zijn niet nodig.

Kies op de [releasepagina](https://github.com/V1rg1lee/TabSpace/releases) een van deze twee bestanden. Beide bevatten dezelfde programma’s.

- **Installatieprogramma**, `TabSpace-0.6.1-alpha.5-win-x64-setup.exe`. Alleen voor je eigen account, met snelkoppelingen en opties naar keuze. Je instellingen blijven behouden bij updates en je kunt het programma netjes verwijderen.
- **Draagbare versie**, `TabSpace-0.6.1-alpha.5-win-x64-portable.zip`. Pak het bestand uit in een eigen map en start `tabspace.exe`.

Beide bestanden zijn nog niet digitaal ondertekend. Windows kan daarom waarschuwen voor een onbekende uitgever. De [snelstartgids](QUICKSTART.md) doorloopt alle stappen, inclusief de bestandscontrole. [Versie kiezen, bijwerken en verwijderen](INSTALL.md)

**Zelf bouwen.** Gebruik Git, Rust 1.88 of nieuwer en de C++-hulpprogramma’s van Visual Studio.

```powershell
git clone https://github.com/V1rg1lee/TabSpace.git
cd TabSpace
powershell -ExecutionPolicy Bypass -File .\build.ps1
.\tabspace.exe
```

Naast de klok verschijnt een pictogram.

## Wat je ermee kunt

### Tabbladen voor verschillende apps

Met `Ctrl+Alt+G` breng je vensters samen onder één balk. Sleep een venster naar de balk om het toe te voegen of sleep een tabblad van de balk af om het uit de groep te halen. Je kunt tabbladen vastmaken, een naam of kleur geven en sorteren. Wijs een tabblad aan voor een voorbeeld of selecteer er meerdere om ze samen te verplaatsen. Apps die als administrator worden uitgevoerd, blijven buiten de groep. [Tabbladen](../../TABS.md)

![Een terminal wordt op de balk van een groep met een editor en een geschiedenisvenster gezet. Een kaartje wijst de plek aan.](../../images/real-tabs.png)

### Gesplitste weergave

Bekijk twee tot acht tabbladen van één groep tegelijk, naast elkaar, onder elkaar of in deelvensters binnen deelvensters. Versleep de scheidingslijnen om de grootte aan te passen. Je kunt de groep nog steeds als geheel verplaatsen. [Gesplitste weergave](../../LAYOUTS.md)

![Een editor en een terminal naast elkaar onder dezelfde balk](../../images/real-split.png)

### Mission Control

Met `Ctrl+Alt+M` zie je alle Ruimten, groepen en vensters op één scherm, met livevoorbeelden. Typ om te zoeken of sleep een groep naar een andere Ruimte. [Alle mogelijkheden](USER_GUIDE.md#mission-control)

| Alles op één scherm | Van de ene Ruimte naar de andere |
|---|---|
| ![Mission Control met bovenaan de Ruimten en daaronder een groep en een venster](../../images/real-mission.png) | ![Een venster onderweg naar een andere Ruimte met een kaartje dat de bestemming aangeeft](../../images/real-mission-drag.png) |

### Eigen Ruimten voor elk scherm

Windows wisselt op alle schermen tegelijk van bureaublad. Met deze optie **ga je op één scherm naar een andere Ruimte terwijl het andere scherm ongewijzigd blijft**. Deze experimentele optie staat standaard uit. [Handleiding en beperkingen](../../SCREEN-SPACES.md)

![Twee schermen. Het hoofdscherm is naar de Ruimte ‘Research’ gegaan, het andere scherm is niet veranderd.](../../images/real-screens.png)

|  | Windows-bureaubladen | Ruimten per scherm |
|---|---|---|
| Gemaakt door | Windows. TabSpace verplaatst groepen tussen de bureaubladen. | TabSpace, naast de bureaubladen van Windows |
| Wisselen | Alle schermen tegelijk | Eén scherm tegelijk of alle schermen samen als je ze koppelt |
| Navigeren met | Vier vingers, `Win+Ctrl+arrows` of Taakweergave | Mission Control, het opdrachtpalet, sneltoetsen of gebaren naar keuze |
| Taakbalk en Alt+Tab van Windows | Tonen de vensters van het huidige bureaublad | Tonen alle vensters. Kies een venster om naar de bijbehorende Ruimte te gaan. |

### Werkprofielen

Sla de groepen, posities en indelingen van een project onder een naam op en herstel ze wanneer je verder wilt werken. TabSpace laat eerst zien wat er wordt verplaatst. Ontbrekende apps starten alleen als je daarom vraagt. Alle vensters blijven open en je kunt het herstel ongedaan maken. [Werkprofielen](../../WORKSPACES.md)

![Overzicht van het herstel voordat er iets wordt verplaatst](../../images/real-workspace.png)

### Alles met het toetsenbord

Met `Ctrl+Alt+P` zoek je opdrachten, tabbladen, groepen, Ruimten en werkprofielen op naam. Met `Ctrl+Alt+S` wissel je tussen groepen en vensters. Je kunt alle sneltoetsen aanpassen en vanuit scripts de [opdrachtregel](../../CLI.md) gebruiken. [Opdrachten](../../COMMANDS.md)

| Opdrachtpalet | Sneltoetsen |
|---|---|
| ![Opdrachtpalet met een opgeslagen werkprofiel dat op naam is gevonden](../../images/real-palette.png) | ![Instellingenpagina waarop je alle sneltoetsen kunt aanpassen](../../images/shortcuts-light.png) |

### Naar keuze

Deze functies staan standaard uit. Voor elke functie is er een knop om de wijziging terug te draaien.

- **`Alt+Tab` per groep** en **één knop per groep op de taakbalk**. [Handleiding](../../INTEGRATION.md)
- **Actieve hoeken, schermranden en muisgebaren**. [Invoer](../../INPUTS.md), [touchpad](../../GESTURES.md)
- **Regels** voor nieuwe vensters, bijvoorbeeld om terminals toe te voegen aan de groep *Development*. [Regels](../../WORKSPACES.md)
- **Een eigen Ruimte op volledig scherm**, ook bedoeld voor virtuele machines. Alleen getest met een simulatie, **nog nooit met een echte virtuele machine**. [Meer informatie](../../VIRTUAL-MACHINES.md)

## Vier begrippen

|  |  |
|---|---|
| **Tabblad** | Eén venster op een tabbladbalk |
| **Groep** | Vensters onder één balk die samen bewegen |
| **Ruimte** | De plek waar groepen en vensters staan. Dit kan een Windows-bureaublad zijn of een [Ruimte op één scherm](../../SCREEN-SPACES.md). |
| **Werkprofiel** | Een bestand waarin je een indeling onder een naam opslaat om die later te herstellen. |

## Als er iets misgaat

Om één tabblad te tonen zet TabSpace de andere vensters van de groep **net buiten beeld**. Ze worden niet gesloten, geminimaliseerd of verborgen. Daarom is het belangrijk om te weten hoe je ze terughaalt.

|  |  |
|---|---|
| Je sluit TabSpace af of drukt op `Ctrl+Alt+Shift+Q` | Alle vensters keren terug. |
| TabSpace crasht | Een tweede proces, het bewakingsproces, zet alle vensters binnen enkele seconden terug. |
| Beide processen stoppen op precies hetzelfde moment | Vensters kunnen buiten beeld blijven **totdat** je dubbelklikt op `restore-windows.cmd` of TabSpace opnieuw start. |

Deze situaties zijn op één computer getest met speciaal daarvoor gemaakte vensters. Meer kunnen we niet garanderen. Sla je werk zoals gewoonlijk op. [Herstel in stappen](RECOVERY.md)

## Geheugengebruik en reactietijd

Eén groep met drie vensters op één computer, gemeten op 28 december 2026. Beide programma’s zijn om beurten twee keer getest.

|  | TabSpace 0.5.4 | WindowTabs 2026.11.20 |
|---|---|---|
| Privégeheugen | 6,7 / 6,8 MB | 39,1 / 39,4 MB |
| Tijd van klik op tabblad tot actief venster, mediaan | 9,5 / 9,0 ms | 25,7 / 26,0 ms |
| Tijd van klik op tabblad tot zichtbare schermwijziging, mediaan | 45,7 / 45,7 ms | 177 / 175 ms |
| Afstand tussen deelvensters bij verslepen via de titelbalk van één deelvenster, 95e percentiel | 22 / 22 px | **14 / 14 px** |

Lees deze cijfers met enige reserve. Ze komen uit een eerdere versie. Versie 0.6.1-alpha.5 is [alleen vergeleken met de versie ervoor](../../BENCHMARKS.md#security-and-performance-work-061-alpha5), met andere schermen (6,9 MB privégeheugen en 62,1 ms tot de schermwijziging). [WindowTabs](https://github.com/leafOfTree/WindowTabs) heeft functies die TabSpace niet heeft en de .NET-runtime telt mee in het geheugengebruik. Op een andere computer kunnen de resultaten verschillen. [Methode en alle resultaten](../../BENCHMARKS.md)

## Verder lezen

| Gebruik |  |
|---|---|
| Aan de slag | [Snelstartgids](QUICKSTART.md) · [Installeren, bijwerken en verwijderen](INSTALL.md) · [Gebruikershandleiding](USER_GUIDE.md) · [Herstel](RECOVERY.md) · [Bekende problemen](KNOWN-ISSUES.md) |
| Indelen | [Tabbladen](../../TABS.md) · [Gesplitste weergave](../../LAYOUTS.md) · [Werkprofielen en regels](../../WORKSPACES.md) · [Ruimten per scherm](../../SCREEN-SPACES.md) · [Virtuele machines](../../VIRTUAL-MACHINES.md) |
| Bedienen | [Opdrachten](../../COMMANDS.md) · [Sneltoetsen, hoeken en randen](../../INPUTS.md) · [Touchpad](../../GESTURES.md) · [Vensterwisselaar, Alt+Tab en taakbalk](../../INTEGRATION.md) · [Opdrachtregel](../../CLI.md) |

| Over het project |  |
|---|---|
| Huidige stand | [Status](../../STATUS.md) · [Compatibiliteit](../../COMPATIBILITY.md) · [Metingen](../../BENCHMARKS.md) · [Klaar voor een alfaversie?](../../READINESS.md) |
| Onder de motorkap | [Architectuur](../../../ARCHITECTURE.md) · [Bestandsindeling van werkprofielen](../../PROFILES.md) |
| Ontwikkeling | [Plannen](../../../ROADMAP.md) · [Wijzigingslogboek](../../../CHANGELOG.md) |

## Meedoen

[Met een ster op GitHub help je ook anderen om TabSpace te ontdekken.](https://github.com/V1rg1lee/TabSpace)

[Een probleem melden of een idee voorstellen](https://github.com/V1rg1lee/TabSpace/issues/new/choose) · [Bijdragen, bouwen en testen](../../../CONTRIBUTING.md) · [Een beveiligingsprobleem melden](../../../SECURITY.md)

**Vertalen.** De referentietaal van de interface is Engels. Je voegt een taal toe met één tekstbestand, zonder opnieuw te compileren. [Zo vertaal je TabSpace](../../../TRANSLATING.md)

## Licentie

[MIT](../../../LICENSE) staat vrij gebruik, aanpassing en verspreiding toe zolang je de auteursrechtvermelding behoudt. Er is geen garantie. Zie de [kennisgevingen](../../../THIRD-PARTY-NOTICES.txt) voor onderdelen van derden in de uitvoerbare bestanden.
