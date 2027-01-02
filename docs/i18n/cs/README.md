<!-- Translation of README.md, version 9eb4f4b36dab. The English page prevails. -->
<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../images/readme/cs-dark.svg">
  <img src="../../images/readme/cs-light.svg" width="100%" alt="TabSpace — Karty pro aplikace ve Windows.">
</picture></p>

<p align="center"><strong>Seskupte různé aplikace na jednom panelu karet, rozdělte zobrazení a přesouvejte okna společně.</strong><br>
Zdarma a s otevřeným zdrojovým kódem · Windows 11 x64 · Bez oprávnění správce, účtu a telemetrie.</p>

<p align="center">
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-setup.exe"><img src="../../images/readme/cs-exe.svg" alt="Stáhnout instalátor (.exe)"></a>
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-portable.zip"><img src="../../images/readme/cs-zip.svg" alt="Přenosná verze (.zip)"></a>
</p>

<p align="center"><strong>Stav: alfa · Soubory bez digitálního podpisu</strong> · <a href="https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.5">Poznámky k vydání (v0.6.1-alpha.5)</a> · <a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
<a href="QUICKSTART.md#co-potřebujete"><img src="https://img.shields.io/badge/Windows%2011-x64-4257C9" alt="Windows 11 x64"></a>
<a href="../../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/Rust-475569?logo=rust" alt="Napsáno v Rustu"></a>
<a href="../../../LICENSE"><img src="https://img.shields.io/badge/MIT-147D72" alt="MIT"></a>
<a href="https://github.com/V1rg1lee/TabSpace"><img src="https://img.shields.io/github/stars/V1rg1lee/TabSpace?style=flat&amp;label=%E2%98%85&amp;logo=github" alt="GitHub ★"></a><br>
Líbí se vám TabSpace? Podpořte vývoj hvězdičkou na GitHubu.</p>

---

<p align="center"><a href="#co-tabspace-umí">Funkce</a> · <a href="#stažení">Stažení</a> · <a href="QUICKSTART.md">Rychlý start</a> · <a href="USER_GUIDE.md">Uživatelská příručka</a> · <a href="KNOWN-ISSUES.md">Známé problémy</a> · <a href="#další-čtení">Všechny návody</a></p>

<details>
<summary>🌐 Číst ve 21 jazycích</summary>

<!-- languages: links to the translated README that exist, and nothing else. The translations do not follow this part. -->
<p align="center"><a href="../../../README.md">English</a> · <a href="../fr/README.md">Français</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../de/README.md">Deutsch</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ko/README.md">한국어</a> · <a href="../nl/README.md">Nederlands</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ru/README.md">Русский</a> · <a href="../pl/README.md">Polski</a> · <a href="../tr/README.md">Türkçe</a> · <a href="../it/README.md">Italiano</a> · <a href="../vi/README.md">Tiếng Việt</a> · <a href="../id/README.md">Bahasa Indonesia</a> · <a href="../uk/README.md">Українська</a> · <a href="../th/README.md">ไทย</a> · <a href="../hi/README.md">हिन्दी</a> · Čeština · <a href="../ar/README.md">العربية</a></p>
<!-- end of the languages -->

</details>

<p align="center"><a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><img src="../../images/readme/demo.svg" width="100%" alt="Přehrát celou ukázku — Mission Control (2:06)"></a><br>
<a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><strong>Přehrát celou ukázku</strong></a> · <em>Animovaná ukázka se zvukem.</em></p>

Deset otevřených oken a v popředí vždycky to nesprávné. TabSpace sdruží okna, která k sobě patří, pod jednu lištu, **i když jsou z různých aplikací**. Editor, terminál a dokumentaci pak můžete společně přesouvat, měnit jejich velikost i přepínat mezi Prostory. Každé okno můžete najít podle názvu nebo si vše prohlédnout na jediné obrazovce.

- **Okna zůstanou běžnými okny.** TabSpace do nich nevkládá kód, nepřipojuje je k jinému programu a nic nespouští jako správce. Po ukončení aplikace se okna vrátí na původní místo.
- **Nízké nároky.** Jediný program v Rustu o velikosti 2 MB. S jednou skupinou zabírá asi 7 MB privátní paměti. V klidu nevykazuje měřitelnou aktivitu. [Výsledky měření](#nároky-v-číslech).
- **Soukromí.** Bez oprávnění správce, účtu, síťového kódu i telemetrie. Přenosná verze nevyžaduje instalaci.

> **Alfa verze.** Vyzkoušeno jen na jednom počítači. Nejdřív si zapamatujte, jak skončit. Zkratka **`Ctrl+Alt+Shift+Q`** vrátí všechna okna na místo a ukončí TabSpace.
> Pak si projděte [známé problémy](KNOWN-ISSUES.md).

## Stažení

Potřebujete 64bitový systém Windows 11. Nepotřebujete oprávnění správce ani další součásti.

Na stránce [vydání](https://github.com/V1rg1lee/TabSpace/releases) si vyberte jeden ze dvou souborů. Oba obsahují stejné programy.

- **Instalační program** `TabSpace-0.6.1-alpha.5-win-x64-setup.exe` nainstaluje TabSpace jen pro vás. Nabízí zástupce, vlastní volby, aktualizace se zachováním nastavení a úplnou odinstalaci.
- **Přenosnou verzi** `TabSpace-0.6.1-alpha.5-win-x64-portable.zip` rozbalte do vlastní složky a spusťte `tabspace.exe`.

Ani jeden soubor zatím není podepsaný, takže Windows může upozornit na neznámého vydavatele. Průvodce [Rychlý start](QUICKSTART.md) vás provede všemi kroky včetně ověření souboru. [Výběr verze, aktualizace a odinstalace](INSTALL.md)

**Ze zdrojového kódu.** Potřebujete Git, Rust 1.88 nebo novější a nástroje C++ pro Visual Studio.

```powershell
git clone https://github.com/V1rg1lee/TabSpace.git
cd TabSpace
powershell -ExecutionPolicy Bypass -File .\build.ps1
.\tabspace.exe
```

U hodin se objeví ikona.

## Co TabSpace umí

### Karty z různých aplikací

Zkratkou `Ctrl+Alt+G` seskupíte okna pod jednu lištu. Další okno přidáte přetažením na lištu. Kartu oddělíte přetažením mimo lištu. Karty můžete připínat, pojmenovávat, barvit a řadit. Když nad kartou zastavíte ukazatel, uvidíte náhled. Můžete vybrat a přesunout i několik karet najednou. Aplikace spuštěné jako správce se vynechávají. [Karty](../../TABS.md)

![Terminál přetažený na lištu skupiny s editorem a historií. Popisek ukazuje, kam se zařadí.](../../images/real-tabs.png)

### Rozdělené zobrazení

Zobrazte dvě až osm karet skupiny najednou, vedle sebe, nad sebou nebo v podoknech uvnitř podoken. Velikost upravíte přetažením oddělovačů. Skupina se dál přesouvá jako celek. [Rozdělené zobrazení](../../LAYOUTS.md)

![Editor a terminál vedle sebe pod společnou lištou](../../images/real-split.png)

### Mission Control

Zkratkou `Ctrl+Alt+M` zobrazíte všechny Prostory, skupiny a okna na jedné obrazovce s živými náhledy. Hledat můžete rovnou psaním. Skupinu můžete přetáhnout do jiného Prostoru. [Možnosti Mission Control](USER_GUIDE.md#mission-control)

| Vše na jedné obrazovce | Z jednoho Prostoru do druhého |
|---|---|
| ![Mission Control s Prostory nahoře a skupinou a oknem dole](../../images/real-mission.png) | ![Přesun okna do jiného Prostoru s popiskem cíle](../../images/real-mission-drag.png) |

### Vlastní Prostory pro každou obrazovku

Windows přepíná plochu na všech obrazovkách současně. S touto volbou **přejdete na jedné obrazovce do jiného Prostoru a druhá zůstane beze změny**. Funkce je experimentální a ve výchozím nastavení vypnutá. [Průvodce a omezení](../../SCREEN-SPACES.md)

![Dvě obrazovky. Hlavní přešla do Prostoru „Výzkum“, druhá zůstala beze změny.](../../images/real-screens.png)

|  | Plochy Windows | Prostory jednotlivých obrazovek |
|---|---|---|
| Kdo je vytváří | Windows. TabSpace mezi nimi přesouvá skupiny. | TabSpace vedle ploch Windows. |
| Přepínání | Všechny obrazovky současně | Jedna obrazovka samostatně nebo všechny po propojení |
| Ovládání | Čtyři prsty, `Win+Ctrl+arrows`, Zobrazení úloh | Mission Control, paleta, vlastní zkratky nebo gesta |
| Hlavní panel a Alt+Tab ve Windows | Zobrazují okna aktuální plochy. | Zobrazují všechna okna. Výběrem okna přejdete do jeho Prostoru. |

### Pracovní sady

Uložte si skupiny, umístění a rozložení oken projektu pod jedním názvem a jindy je obnovte. TabSpace předem ukáže, co se přesune. Chybějící aplikaci spustí jen na požádání, nic nezavře a změny můžete vrátit zpět. [Pracovní sady](../../WORKSPACES.md)

![Náhled obnovení před přesunem oken](../../images/real-workspace.png)

### Vše z klávesnice

Pomocí `Ctrl+Alt+P` najdete podle názvu příkazy, karty, skupiny, Prostory a pracovní sady. Zkratkou `Ctrl+Alt+S` přepínáte mezi skupinami a okny. Každou zkratku lze změnit. Pro skripty je k dispozici [příkazový řádek](../../CLI.md). [Příkazy](../../COMMANDS.md)

| Paleta příkazů | Zkratky |
|---|---|
| ![Paleta příkazů s uloženou pracovní sadou vyhledanou podle názvu](../../images/real-palette.png) | ![Stránka pro změnu všech klávesových zkratek](../../images/shortcuts-light.png) |

### Volitelné funkce

Tyto funkce jsou zpočátku vypnuté. Každou můžete tlačítkem opět vypnout.

- **`Alt+Tab` po skupinách** a **jedno tlačítko na hlavním panelu pro každou skupinu**. [Průvodce](../../INTEGRATION.md)
- **Rohy a okraje obrazovky, gesta myší**. [Ovládání](../../INPUTS.md), [touchpad](../../GESTURES.md)
- **Pravidla** pro nová okna, například „Terminály se přidají do skupiny *Vývoj*“. [Pravidla](../../WORKSPACES.md)
- **Vlastní Prostor pro režim celé obrazovky**, určený i pro virtuální počítače. **Na skutečném virtuálním počítači se funkce nezkoušela**, jen v simulaci. [Podrobnosti](../../VIRTUAL-MACHINES.md)

## Čtyři pojmy

|  |  |
|---|---|
| **Karta** | Jedno okno na liště |
| **Skupina** | Okna pod jednou lištou, která se přesouvají společně |
| **Prostor** | Místo, kde jsou skupiny a okna. Může to být plocha Windows nebo [Prostor jedné obrazovky](../../SCREEN-SPACES.md). |
| **Pracovní sada** | Pojmenovaný soubor s uloženým uspořádáním pro pozdější obnovení. Není to místo pro okna. |

## Když se něco nepovede

Aby byla vidět jen jedna karta, TabSpace umístí ostatní okna skupiny **těsně za okraj obrazovek**. Nezavírá je, neminimalizuje ani neskrývá. Proto je důležité vědět, jak je vrátit zpět.

|  |  |
|---|---|
| Ukončíte TabSpace nebo stisknete `Ctrl+Alt+Shift+Q` | Všechna okna se vrátí. |
| TabSpace spadne | Ochranný proces běžící samostatně vrátí okna během několika sekund. |
| Oba procesy skončí ve stejném okamžiku | Okna mohou zůstat mimo dohled, **dokud** dvakrát nekliknete na `restore-windows.cmd` nebo znovu nespustíte TabSpace. |

Tyto situace se testují se speciálně vytvořenými okny na jednom počítači. Víc nelze zaručit. Práci si dál ukládejte jako obvykle. [Obnovení krok za krokem](RECOVERY.md)

## Nároky v číslech

Jedna skupina tří oken na jednom počítači, 28. prosince 2026. Dvě měření každého programu, střídavě.

|  | TabSpace 0.5.4 | WindowTabs 2026.11.20 |
|---|---|---|
| Privátní paměť | 6,7 / 6,8 MB | 39,1 / 39,4 MB |
| Od kliknutí na kartu po aktivaci okna, medián | 9,5 / 9,0 ms | 25,7 / 26,0 ms |
| Od kliknutí na kartu po vykreslení na obrazovce, medián | 45,7 / 45,7 ms | 177 / 175 ms |
| Rozdělené zobrazení při tažení za záhlaví podokna, vzdálenost mezi podokny, 95 % | 22 / 22 px | **14 / 14 px** |

Čísla berte s rezervou. Pocházejí ze starší verze. Verze 0.6.1-alpha.5 se porovnávala [jen s předchozí verzí](../../BENCHMARKS.md#security-and-performance-work-061-alpha5) a na jiných obrazovkách (6,9 MB, do vykreslení 62,1 ms). [WindowTabs](https://github.com/leafOfTree/WindowTabs) má funkce, které TabSpace nemá, a do spotřeby paměti se započítává i prostředí .NET. Na jiném počítači se výsledky budou lišit. [Metodika a úplné výsledky](../../BENCHMARKS.md)

## Další čtení

| Používání |  |
|---|---|
| Začínáme | [Rychlý start](QUICKSTART.md) · [Instalace, aktualizace a odinstalace](INSTALL.md) · [Uživatelská příručka](USER_GUIDE.md) · [Obnovení](RECOVERY.md) · [Známé problémy](KNOWN-ISSUES.md) |
| Uspořádání | [Karty](../../TABS.md) · [Rozdělené zobrazení](../../LAYOUTS.md) · [Pracovní sady a pravidla](../../WORKSPACES.md) · [Prostory jednotlivých obrazovek](../../SCREEN-SPACES.md) · [Virtuální počítače](../../VIRTUAL-MACHINES.md) |
| Ovládání | [Příkazy](../../COMMANDS.md) · [Zkratky, rohy a okraje](../../INPUTS.md) · [Touchpad](../../GESTURES.md) · [Přepínač, Alt+Tab a hlavní panel](../../INTEGRATION.md) · [Příkazový řádek](../../CLI.md) |

| O projektu |  |
|---|---|
| Současný stav | [Stav projektu](../../STATUS.md) · [Kompatibilita](../../COMPATIBILITY.md) · [Měření](../../BENCHMARKS.md) · [Připraveno na alfa verzi?](../../READINESS.md) |
| Uvnitř programu | [Architektura](../../../ARCHITECTURE.md) · [Formát pracovních sad](../../PROFILES.md) |
| Vývoj | [Plán](../../../ROADMAP.md) · [Přehled změn](../../../CHANGELOG.md) |

## Zapojte se

[Hvězdička na GitHubu také pomůže ostatním objevit TabSpace.](https://github.com/V1rg1lee/TabSpace)

[Nahlásit problém nebo navrhnout vylepšení](https://github.com/V1rg1lee/TabSpace/issues/new/choose) · [Přispívání, sestavení a testování](../../../CONTRIBUTING.md) · [Nahlásit bezpečnostní problém](../../../SECURITY.md)

**Překlady.** Rozhraní je v angličtině. Každý další jazyk přidáte jedním textovým souborem bez kompilace. [Jak překládat](../../../TRANSLATING.md)

## Licence

[MIT](../../../LICENSE) umožňuje program volně používat, upravovat a šířit při zachování upozornění na autorská práva. Program se dodává bez záruky. Součásti třetích stran ve spustitelných souborech uvádějí [licenční informace](../../../THIRD-PARTY-NOTICES.txt).
