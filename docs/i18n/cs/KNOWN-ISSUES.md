<!-- Translation of docs/KNOWN-ISSUES.md, version 3b2412ed5cb5. The English page prevails. -->
# Známé problémy verze 0.6.1-alpha.4

Alfa verze vyzkoušená na **jednom počítači** (Windows 11, sestavení 26300, dvě obrazovky se 120 a 96 dpi). Používá ji zatím málo lidí. Pamatujte si, [jak bezpečně skončit](RECOVERY.md), a ukládejte si práci jako obvykle.

## Co se může pokazit

|  |  |
|---|---|
| Nepodepsaný program | Instalační program ani TabSpace nemají certifikát. Při prvním spuštění může SmartScreen zobrazit varování a Inteligentní řízení aplikací může spuštění zablokovat. |
| Aplikace spuštěné jako správce | Windows nedovolí aplikaci TabSpace přesouvat jejich okna, proto je vynechá. |
| Instalační program | Automatické testy na počítačích GitHubu (Windows Server 2025, jedna obrazovka) a ruční zkouška jedním člověkem na Windows 11. |
| Windows 10, ARM a další sestavení Windows 11 | Nevyzkoušeno. |
| Skutečné restartování Windows s opětovným vytvořením skupin | Nevyzkoušeno. |
| Aktualizace Windows | Přesun skupiny do jiného Prostoru závisí na nezdokumentovaných částech Windows. Pokud se změní, přesun přestane fungovat. Karty budou fungovat dál. |
| Současné ukončení aplikace TabSpace a ochranného procesu | Okna mohou zůstat mimo obrazovku až do spuštění `restore-windows.cmd` nebo příštího spuštění aplikace. |
| Těsně po otevření nabídky Start | Kliknete-li na kartu za méně než desetinu sekundy po otevření nabídky, může kliknutí zachytit nabídka. |
| Jediný stín (na začátku zapnutý), karty s vlastní velikostí | Vyzkoušeno s testovacími okny, jen na jedné obrazovce. Karty, které nejsou zobrazené, čekají mimo obrazovky: pokud tam kartu zavře hlavní panel nebo sama aplikace, může se aplikace příště otevřít mimo dohled. Zavřete ji raději z lišty karet |
| Pád TabSpace se zapnutými plochami jednotlivých obrazovek | Test prošel jen 2krát z 5, příčina není známa, a od té doby se neopakoval: potřebuje dvě obrazovky. Pokud okno zůstane mimo dohled, postupujte podle [návodu k obnovení](RECOVERY.md) |
| Otevření aplikace ve skupině přes `+` | Při testech se jednou okno otevřelo mimo skupinu. Příčina není známá. |
| Zpoždění lišty o 0,2 s | Vyskytlo se jednou, od té doby už ne. Příčina není známá. |
| Rychlá změna velikosti v rozděleném zobrazení se čtyřmi a více podokny | U oddělovačů na chvíli prosvítá pozadí (ve 13 % snímků se čtyřmi podokny, ve 32 % s osmi). U aplikací s pomalým vykreslováním se objevují prázdná místa. |
| Soubory puštěné na kartu složky (zatím nevydáno) | Vyzkoušeno jen s Průzkumníkem souborů na jednom počítači. Pokud se žádná složka nenajde, nic se nestane a soubory zůstanou, kde jsou. |
| Podokna v podoknech, stohy, podmínky pravidel, gesta z více pohybů (zatím nevydáno) | Vyzkoušeno jen s testovacími okny na jedné obrazovce. |
| Zaneprázdněná aplikace minimalizovaná asi desetinu sekundy po kliknutí na její kartu | TabSpace ji občas jednou vrátí zpět. Minimalizujte ji znovu. Opraveno ve zdrojovém kódu, zatím nevydáno: od té doby 15 úspěšných pokusů z 15 (`minimize-unannounced`). |
| Hra v režimu celé obrazovky | TabSpace do ní nezasahuje. Hry s ochranou proti podvádění jsme nezkoušeli. |
| Prohlížeč v režimu celé obrazovky ve vlastním Prostoru | Nevyzkoušeno v prohlížečích Chrome, Edge ani Firefox. Vyzkoušeno s videem ve VS Code. |
| Předčítání a další čtečky obrazovky | Lišta se čte jako jeden text. V Mission Control se čte jen vybraný prvek. |

## Ve výchozím nastavení vypnuto

Tyto funkce mění chování Windows nebo jsou méně vyzkoušené. Začnou fungovat, až je zapnete. [Každou můžete opět vypnout](RECOVERY.md#jak-vrátit-ovládání-systému-windows).

- **Prostory jednotlivých obrazovek** a **Prostory pro režim celé obrazovky** jsou experimentální. Windows je nenabízí, a tak je TabSpace napodobuje přesouváním oken mimo obrazovky. Hlavní panel i Alt+Tab ve Windows dál zobrazují všechna okna. Odpojení obrazovky se jen simulovalo, skutečné odpojení jsme nezkoušeli.
- **Virtuální počítače** se rozpoznávají podle názvu programu. **Skutečné prostředí VirtualBox, VMware, Hyper-V ani vzdálenou relaci jsme nezkoušeli.**
- **Alt+Tab** ovládané aplikací TabSpace a **jedno tlačítko pro každou skupinu** na hlavním panelu.
- Rohy, okraje, gesta, automatická pravidla a spouštění s Windows.

## Jazyky

Rozhraní je k dispozici v angličtině a ve dvaceti překladech. Prošly automatickou kontrolou a vizuální kontrolou na jednom počítači, ale **zatím je nečetli rodilí mluvčí**. [Opravy vítáme](../../../TRANSLATING.md). Názvy kláves zůstávají v angličtině. V arabštině je rozhraní uspořádané zprava doleva; vyzkoušeno bylo jen s testovacími okny, bez arabské klávesnice.

## Další informace

[Kompatibilita podle aplikací](../../COMPATIBILITY.md) · [Stav a priority](../../STATUS.md) · [Měření](../../BENCHMARKS.md)
