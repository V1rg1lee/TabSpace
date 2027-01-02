<!-- Translation of docs/INSTALL.md, version 8cb987653b42. The English page prevails. -->
# Instalace, aktualizace a odinstalace

Obě verze obsahují stejné dva programy. Obě vyžadují 64bitový systém Windows 11 a obejdou se bez oprávnění správce.

|  | Instalační program | Přenosná verze |
|---|---|---|
| Soubor | `TabSpace-<version>-win-x64-setup.exe` | `TabSpace-<version>-win-x64-portable.zip` |
| Vhodné pro | Většinu uživatelů | USB disk, vyzkoušení nebo počítač, na kterém nelze nic instalovat |
| Umístění | `%LocalAppData%\Programs\TabSpace` nebo složka podle vašeho výběru | Složka, do které archiv rozbalíte |
| Zástupci a spouštění s Windows | Volba při instalaci | Spouštění s Windows najdete v aplikaci TabSpace v části **Nastavení** > **Obecné** |
| Nastavení | Ve složce `state` vedle programu | Stejné umístění |
| Aktualizace | Spusťte nový instalační program. | Nahraďte soubory a zachovejte `state`. |
| Odebrání | **Nastavení > Aplikace > Nainstalované aplikace** | Odstraňte složku. |

Ani jedna verze není podepsaná. Windows může upozornit na neznámého vydavatele. [Jak postupovat](QUICKSTART.md#2-spuštění). Nikdy kvůli tomu nevypínejte ochranu Windows.

## Instalační program

Nejdřív se zeptá na jazyk instalace. Jazyk aplikace TabSpace si vyberete na jedné z dalších stránek.

Po výběru složky zvolíte výchozí nastavení.

- **Standardní** zahrnuje karty, rozdělené zobrazení, Mission Control a zkratky. `Alt+Tab` a hlavní panel fungují jako ve Windows.
- **Rozšířené** nabízí totéž, navíc `Alt+Tab` zobrazí skupiny a každá skupina bude mít na hlavním panelu jedno tlačítko.

![Stránka instalačního programu pro výběr výchozího nastavení](../../images/installer.png)

Na další stránce můžete jednotlivě nastavit zástupce, spouštění s Windows, `Alt+Tab`, hlavní panel a experimentální [Prostory jednotlivých obrazovek](../../SCREEN-SPACES.md), které jsou v obou případech vypnuté. Vše můžete později změnit v části **Nastavení** aplikace TabSpace. Volbu [Prostor pro režim celé obrazovky](../../SCREEN-SPACES.md) tu nenajdete. Potřebuje seznam aplikací, které si vyberete v TabSpace.

Instalace nepřidává žádnou službu ani ovladač, neovlivní ostatní uživatele počítače a nevyžaduje restartování.

## Aktualizace

Spusťte instalační program nové verze. Zachová složku, nastavení, skupiny, pracovní sady, jazyk a volby a nebude se na ně znovu ptát. Pokaždé se zeptá jen na jazyk samotné instalace.

Pokud TabSpace běží, nejdřív vrátí všechna okna na místo a ukončí se stejně jako při stisknutí `Ctrl+Alt+Shift+Q`. Instalační program to ověří. Pokud se to nepodaří, **nic se nezmění**. TabSpace se nikdy neukončuje násilně. Skupiny se znovu vytvoří při příštím spuštění.

## Odinstalace

Vyberte **Nastavení > Aplikace > Nainstalované aplikace > TabSpace > Odinstalovat**. TabSpace vrátí všechna okna na místo a ukončí se. Pokud by některé okno mohlo zůstat mimo dohled, odinstalace se zastaví a zachová soubory potřebné k jeho návratu. Viz [Obnovení](RECOVERY.md).

Pokud nepožádáte o odstranění nastavení, skupin a pracovních sad, zůstanou zachované. Při další instalaci do stejné složky je TabSpace znovu najde. Soubory, které TabSpace nevytvořil, se nikdy nemažou.

## Obě verze na jednom počítači

Současně může běžet jen jedna kopie aplikace TabSpace bez ohledu na verzi. Spuštěním druhé se v první otevře seznam oken, která lze seskupit.

Instalační program ponechá přenosnou kopii i s nastavením na místě a odmítne ji přepsat. Pokud chcete nastavení přenést, ukončete TabSpace a zkopírujte **složku `state`** z přenosné kopie do složky nainstalované kopie. Volbu **Spouštět s Windows** zapněte v kopii, kterou si ponecháte. Windows má pro obě jen jednu položku.

## Bez dotazů

| Volba instalačního programu |  |
|---|---|
| `/VERYSILENT /SUPPRESSMSGBOXES` | Instalace bez okna. Kód 0 znamená úspěch, jiný kód znamená, že se nic nezměnilo. |
| `/DIR="C:\My folder"` | Cílová složka |
| `/TASKS="startmenu,desktop,startup,alttab,taskbar,screenspaces"` | Při první instalaci použít právě tyto volby |
| `/LANG=en` | Jazyk |
| `/LOG="file"` | Záznam provedených akcí. Obsahuje cesty z vašeho počítače. |

Odinstalační program `unins000.exe` ve složce aplikace TabSpace podporuje také první a poslední volbu a navíc `/REMOVESETTINGS=yes`.
