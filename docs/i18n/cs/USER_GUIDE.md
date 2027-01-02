<!-- Translation of docs/USER_GUIDE.md, version 64f2028cc31e. The English page prevails. -->
# Uživatelská příručka

Co všechno můžete dělat myší, klávesnicí a v nastavení. Na začátek doporučujeme [Rychlý start](QUICKSTART.md). Při potížích přejděte na stránku [Obnovení](RECOVERY.md).

**Začínáte?** TabSpace při prvním spuštění nabídne prohlídku. Chcete-li ji zopakovat: ikona u hodin > **Nastavení** > **Obecné** > **Spustit prohlídku**.

## Karty a skupiny

| Akce | Výsledek |
|---|---|
| **`Ctrl+Alt+P`** | [Paleta příkazů](#příkazy-a-zkratky). Napište, co chcete udělat nebo kam přejít. |
| `Ctrl+Alt+G` | Výběr oken do skupiny (šipky, Space, Enter, Escape)  |
| `Ctrl+A` | Vybere všechna okna v seznamu, která lze seskupit, včetně těch, která uvidíte až po posunutí seznamu. Výběr jednotlivých oken zrušíte kliknutím nebo klávesou Space. |
| Poklepejte na prázdné místo na panelu karet | Maximalizuje skupinu nebo obnoví její předchozí velikost |
| Podržení ukazatele na tlačítku maximalizace na liště | Výběr místa pro celou skupinu z rozložení Windows 11 nebo TabSpace. Podržíte-li předtím `Shift`, zobrazí se ta druhá |
| Kliknutí na kartu, `Ctrl+Alt+→` / `Ctrl+Alt+←` | Přepnutí karty |
| Přetažení karty, `Ctrl+Alt+Shift+→` / `←` | Přesun karty po liště |
| Přetažení karty na **jinou lištu** | Přesun do dané skupiny |
| Přetažení karty na **záhlaví samostatného okna** | Nová skupina s tímto oknem |
| Podržení karty nad vlastním oknem u některého z okrajů | [Rozdělené zobrazení](../../LAYOUTS.md) několika karet najednou |
| Puštění karty **kdekoli jinde** | Opět samostatné okno v původní velikosti |
| Tažení za záhlaví okna nebo prázdnou část lišty | Přesun celé skupiny |
| Přetažení skupiny na jinou lištu | Sloučení obou skupin |
| Přetažení okna na lištu nebo na `+` | Přidání do skupiny na vyznačené místo |
| `Escape` nebo kliknutí pravým tlačítkem během přetahování | Zrušení akce beze změn |
| Dvojité kliknutí na název skupiny | Přejmenování skupiny (poprvé klikněte pravým tlačítkem na kartu) |
| Zastavení ukazatele na neaktivní kartě | Náhled jejího okna |
| Šipka na konci plné lišty, `Ctrl+Alt+↓` | Seznam všech karet. Kolečkem můžete lištu posouvat. |
| `×` nebo kliknutí prostředním tlačítkem | Žádost aplikaci o zavření okna |
| Přetažení prázdné části lišty k hornímu, levému nebo pravému okraji obrazovky | Maximalizace skupiny nebo přichycení k příslušné polovině obrazovky |
| `Ctrl` a kliknutí, `Shift` a kliknutí | Výběr více karet pro společný přesun, připnutí nebo zavření |
| Dvojité kliknutí na kartu | Pojmenování karty |
| Kliknutí pravým tlačítkem na `+` | Otevření aplikace ve skupině |
| Klikněte na `…` | hlavní akce skupiny: odpojit okno, pojmenovat, seřadit, maximalizovat, rozpustit |
| Kliknutí pravým tlačítkem na vybrané karty > *Stoh karet* | Spojení karet pod jeden název: [stoh](../../TABS.md#stacks-tabs-folded-into-one). Kliknutím na název ho sbalíte nebo rozbalíte |
| Podržení přetahovaného souboru nad kartou | Zobrazení okna, do kterého můžete soubor pustit. Na kartu okna Průzkumníka lze soubor [pustit hned](../../TABS.md#carry-a-file-to-a-tab) |
| Kliknutí pravým tlačítkem na kartu | Další možnosti včetně připnutí, barvy, řazení, zavření více oken, umístění a velikosti lišty, režimu vždy navrchu a Prostorů |
| **`Ctrl+Alt+M`** nebo nabídka ikony | [Mission Control](#mission-control) |
| **`Ctrl+Alt+S`** | [Přepínač](../../INTEGRATION.md) skupin a oken od naposledy použitých |
| `Ctrl+Alt+↑` nebo nabídka ikony | Seznam Prostorů |
| Kliknutí pravým tlačítkem na ikonu | [Pracovní sady a pravidla](../../WORKSPACES.md), nastavení, obnovení poslední rozpuštěné skupiny |
| **`Ctrl+Alt+Shift+Q`** | **Vše obnovit a ukončit** |

**[Úplný průvodce kartami](../../TABS.md)** · [Rozdělené zobrazení](../../LAYOUTS.md)

| Náhled po zastavení ukazatele na kartě | Přetažení karty na jinou lištu |
|---|---|
| ![Náhled karty v pozadí](../../images/preview-dark.png) | ![Přetahování karty do jiné skupiny s popiskem cíle](../../images/move-dark.png) |

Při přetahování se vedle ukazatele zobrazuje malý popisek. Ukazuje, co se stane po uvolnění tlačítka myši. Do té doby se nic nemění.

Během přesouvání skupiny nebo změny její velikosti je na obrazovce jen aktivní okno. Ostatní čekají mimo obrazovky. Má-li skupina jediný stín, což je výchozí stav, čekají tam stále.

## Pojmy

|  |  |
|---|---|
| **Karta** | Jedno okno na liště |
| **Skupina** | Okna pod jednou lištou, která se přesouvají společně |
| **Stoh** | Několik karet skupiny spojených pod jedním názvem |
| **Prostor** | Místo, kde jsou skupiny a okna. Virtuální plocha Windows nebo po zapnutí [příslušné volby](../../SCREEN-SPACES.md) jeden z Prostorů, které TabSpace vytváří pro každou obrazovku zvlášť. |
| **Pracovní sada** | Pojmenovaný soubor s uloženým uspořádáním pro [pozdější obnovení](../../WORKSPACES.md). Není to místo pro okna. |

## Mission Control

Zkratkou `Ctrl+Alt+M` zobrazíte vše na jedné obrazovce. Nahoře jsou Prostory, pod nimi skupiny vybraného Prostoru, jejich karty a okna mimo skupiny. Náhledy jsou živé.

![Mission Control s Prostory nahoře, pod nimi skupina se dvěma viditelnými kartami a okno](../../images/real-mission.png)

| Akce | Výsledek |
|---|---|
| Psaní | Hledání ve všech Prostorech podle aplikace, názvu okna, skupiny nebo Prostoru. Klávesou `Enter` přejdete na první výsledek. |
| Šipky, `Tab`, `Enter` | Výběr Prostoru, dlaždice nebo karty a přechod na výběr |
| Kliknutí na Prostor | Náhled obsahu bez přepnutí. Druhým kliknutím do Prostoru přejdete. |
| Kliknutí na dlaždici nebo kartu | Přechod na okno v jeho Prostoru |
| Přetažení skupiny na Prostor nebo na `+` | Přesun do vybraného nebo nového Prostoru |
| Přetažení karty nebo okna na skupinu, okno, Prostor nebo prázdné místo | Připojení ke skupině, vytvoření skupiny, přesun nebo opuštění skupiny |
| Zastavení nad Prostorem při přetahování | Zobrazení dlaždic, na které můžete položku přetáhnout |
| Přetažení karty v rámci dlaždice, `Ctrl+←` / `Ctrl+→` | Změna pořadí karet |
| Přetažení skupiny na jinou skupinu nebo okno | Sloučení |
| `Ctrl+S`, `Ctrl+O` | Uložení vybraného Prostoru jako [pracovní sady](../../WORKSPACES.md) nebo otevření pracovních sad |
| `Ctrl` a kliknutí, `Shift` a kliknutí, `Space` | Výběr více oken ke společnému přetažení |
| Kliknutí pravým tlačítkem na kartu, `Shift+F2` | Nabídka karty nebo pojmenování karty |
| `F2`, dvakrát `Delete` | Přejmenování Prostoru nebo skupiny, případně odebrání prázdného Prostoru, který právě není na obrazovce |
| `Escape` | Postupně zruší přetahování, vymaže hledání a zavře přehled. Nic se nezmění. |

| Přesun okna do jiného Prostoru | Sloučení dvou skupin |
|---|---|
| ![Přesun okna do jiného Prostoru s popiskem cíle](../../images/real-mission-drag.png) | ![Skupina přetažená na jinou skupinu](../../images/mission-control-join-light.png) |

Mission Control se otevře na obrazovce s ukazatelem. Po zavření už Mission Control na pozadí neběží. Pokud aplikace zakazuje zachycení obrazovky, uvidíte místo náhledu ikonu. Aplikaci otevřete stejně jako ostatní. Otevření Mission Control třemi prsty popisuje část [Gesta](../../GESTURES.md).

## Příkazy a zkratky

- Paleta najde příkazy, otevřené karty, skupiny, Prostory a uložené pracovní sady. [Všechny příkazy](../../COMMANDS.md).
- V nabídce ikony vyberte **Nastavení** > **Klávesové zkratky**. Můžete změnit libovolnou zkratku nebo ji přiřadit pracovní sadě, Prostoru či skupině. Na konflikty vás TabSpace upozorní před uložením.
- V části **Nastavení** > **Rohy, okraje a gesta** vyberete, co lze spustit myší a u kterých aplikací se funkce nepoužijí. Zpočátku je vše vypnuté. [Průvodce](../../INPUTS.md).
- Když TabSpace běží, můžete z terminálu nebo skriptu použít `.\tabspace-cli.exe tabs next`. [Příkazový řádek](../../CLI.md).

## Prostory

Gesta čtyřmi prsty, `Win+Ctrl+arrows` i Zobrazení úloh fungují jako obvykle. Skupiny a lišty se přepínají s plochami. V seznamu přejdete do Prostoru šipkami a klávesou Enter, číslicí nebo kliknutím. Klávesou `F2` ho přejmenujete a posledním řádkem vytvoříte nový.

Při přesunu si skupina zachová okna, název, polohu i aktivní kartu. Vy zůstanete na místě (to můžete změnit pomocí `follow-moved-group`). Okno přesunuté jinam přes Zobrazení úloh opustí skupinu. Okno zobrazené na všech plochách nemůže skupinu následovat, takže ji také opustí.

TabSpace vytváří, přejmenovává a opouští plochy jen na požádání. Plochu lze odebrat jen v Mission Control a jen tehdy, když je prázdná. Tato funkce závisí na nezdokumentovaných rozhraních Windows. Pokud je aktualizace naruší, přesouvání a vytváření ploch přestanou fungovat. Karty budou fungovat dál.

Vlastní Prostory pro každou obrazovku jsou ve výchozím nastavení vypnuté. Viz [Prostory jednotlivých obrazovek](../../SCREEN-SPACES.md).

## Nastavení

Klikněte na ikonu pravým tlačítkem nebo upravte soubor `state\settings.txt`, který se načítá při spuštění.

| Klíč | Hodnoty | Výchozí hodnota |
|---|---|---|
| `theme` | `system`, `light`, `dark` | `system` |
| `bar` | `normal` (36 px), `compact` (28 px), `icons` | `normal` |
| `bar-side` | `top`, `bottom`, `left`, `right` | `top` |
| `bar-hide` | `never`, `always` (najetím na tenkou čáru zobrazíte lištu) | `never` |
| `bar-width` | Šířka lišty vlevo nebo vpravo, 120 až 400 | `200` |
| `close-button` | `active`, `hover`, `never` | `active` |
| `new-group-size` | `original`, `maximized` | `original` |
| `new-group-order` | `application`, `chosen` | `application` |
| `one-shadow` | `yes`, `no` | `yes` |
| `group-close-button` | `yes`, `no`: *Tlačítko Zavřít* (**Nastavení** > **Skupiny**) | `yes` |
| `snap-picker` | `windows`, `tabspace`: *Rozložení po najetí na tlačítko Maximalizovat* | `windows` |
| `folder-drops` | `yes`, `no`: [Pouštět soubory na kartu složky](../../TABS.md#carry-a-file-to-a-tab) | `yes` |
| `own-sizes` | `yes`: každá karta si zachová vlastní velikost a skupina převezme velikost zobrazené karty; `no` | `no` |
| `regroup` | `applications`, `same-windows`, `no` | `applications` |
| `hotkeys` | `yes`, `no` | `yes` |
| `previews` | `yes`, `no` | `yes` |
| `wrap` | `yes` (po poslední kartě následuje první), `no` | `yes` |
| `follow-moved-group` | `yes` (přejít do Prostoru, kam se přesunula skupina), `no` | `no` |
| `restore-spaces` | `yes` (při spuštění vrátit skupinu nalezenou v jiném Prostoru do původního), `no` | `no` |
| `mission-control-screen` | `pointer`, `active-window` (kde se otevře Mission Control) | `pointer` |
| `animations` | `yes`, `no`. Animace jsou vypnuté i tehdy, když je nezobrazuje Windows. | `yes` |
| `language` | `en`, `system` nebo kód souboru ze složky `locales` | `en` |
| `next-tab`, `previous-tab`, `move-tab-right`, `move-tab-left`, `list-tabs`, `new-group`, `spaces`, `mission-control`, `quit` | Zkratka jako `Ctrl+Alt+Right` nebo `Win+F6`, případně `none` | Viz [výše](#karty-a-skupiny) |
| `palette` | Totéž | `Ctrl+Alt+P` |
| `recent-tab`, `tab-menu`, `rename-tab`, `pin-tab`, `show-bar` | Totéž | `none` |
| `tab-keys` | Například `Ctrl+Win` spolu s číslicí od 1 do 9 přejde na příslušnou kartu, případně `none` | `none` |
| `color` | `program.exe blue`, každý program na samostatném řádku | Žádná |
| `exclude` | Název programu, jehož okna se nikdy neseskupí. Každý program na samostatném řádku. | Žádný |
| `bar-theme`, `saved-theme`, `snap-layout` | **Nastavení** > **Motivy lišty karet**; **Nastavení** > **Vzhled** > **Vlastní rozložení** | Žádný |
| `switcher`, `alt-tab`, `taskbar-groups`… | Viz [Integrace](../../INTEGRATION.md#in-the-settings-file) | Vypnuto kromě přepínače |
| `screen-spaces`… | Viz [Prostory jednotlivých obrazovek](../../SCREEN-SPACES.md#in-the-settings-file) | Vypnuto |
| `bind`, `corners`, `edges`, `gesture-keys`, `quiet`… | Viz [Ovládání](../../INPUTS.md#in-the-settings-file) | Vypnuto |

Náhledy vykresluje přímo Windows z živého okna. TabSpace obraz nikdy nedostane, takže nic nezaznamenává ani neukládá. U oken, která zakazují zachycení obrazovky, se náhled nezobrazí.

Při nastavení `regroup = applications` se skupina znovu vytvoří i s jiným oknem stejného programu, když původní okno už neexistuje, například po restartování počítače. Volba `same-windows` přijímá jen dosud otevřená okna.

**Přechod z verze 0.1.0.** Nastavení a skupiny ve složce `etat\` se jednou načtou a zkopírují do `state\` pod anglickými názvy. Stará složka zůstane zachovaná, takže můžete dál používat verzi 0.1.0. Viz [Architektura](../../../ARCHITECTURE.md#data-of-version-010).

## Přepínání karet třemi prsty

Tuto volbu nastavíte sami. TabSpace nastavení Windows nemění. Otevřete Nastavení > Bluetooth a zařízení > Touchpad > Upřesnit gesta a nahrajte `Ctrl+Alt+→` pro potažení doleva a `Ctrl+Alt+←` pro potažení doprava. Gesta čtyřmi prsty ponechte beze změny. Windows je používá k přepínání ploch. Postup a omezení najdete v části [Gesta](../../GESTURES.md).
