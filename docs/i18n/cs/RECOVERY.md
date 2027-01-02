<!-- Translation of docs/RECOVERY.md, version 56d4efacdf8b. The English page prevails. -->
# Obnovení

Aby byla vidět jen jedna karta, TabSpace přesune ostatní okna skupiny těsně za okraj obrazovek. Jsou to dál běžná okna aplikací, které běží i po ukončení TabSpace. Pokud ale okno zůstane za okrajem, neuvidíte ho, dokud se nevrátí. Při ukončení vrátí okna TabSpace, při pádu se o to postará samostatný ochranný proces. Tady najdete postup pro případ, že to nestačí.

## Zkuste postupně tyto kroky

|  | Postup | Co se stane |
|---|---|---|
| 1 | **`Ctrl+Alt+Shift+Q`** | Všechna okna se vrátí na původní místo a TabSpace se ukončí. |
| 2 | Ikona u hodin > **Vše obnovit a ukončit** | Totéž. |
| 3 | Pokud jste TabSpace nainstalovali, vyberte nabídku Start > **Vrátit okna na původní místo (TabSpace)**. Můžete také dvakrát kliknout na **`restore-windows.cmd`** ve složce programu nebo spustit `.\tabspace.exe restore`. | Stejný výsledek bez použití nabídky aplikace. Pokud už TabSpace neběží nebo do tří sekund neodpoví, okna se vrátí podle deníku obnovení. |
| 4 | Ukončete `tabspace.exe` ve Správci úloh (`Ctrl+Shift+Esc`). | Samostatný ochranný proces vrátí okna během několika sekund. |
| 5 | Znovu spusťte `tabspace.exe` a potom ho ukončete. | Při spuštění se vrátí okna, která po nestandardním ukončení zůstala mimo obrazovku. |

Pokud nevidíte jen okna z ostatních Prostorů obrazovky, vyberte ikonu > **Zobrazit všechna okna ze všech Prostorů**. TabSpace poběží dál.

## Okno stále není vidět

Přímo ve Windows bez aplikace TabSpace postupujte takto.

1. Přepněte na okno pomocí `Alt+Tab` nebo klikněte na jeho tlačítko na hlavním panelu.
2. Zkratkou `Win+Shift+←` nebo `Win+Shift+→` přesuňte aktivní okno na jinou obrazovku. Pomocí `Win+↑` ho maximalizujete.
3. Pomocí `Win+Tab` zjistíte, jestli je na jiné ploše.

Pokud už aplikace není na hlavním panelu a její proces skončil, ukončila se sama. TabSpace zavírá okna jen na požádání.

## Po restartování počítače

Původní okna jsou jako obvykle pryč. Jakmile otevřete stejné aplikace, skupiny se znovu vytvoří. Pokud tomu chcete zabránit, přidejte `regroup = no` do souboru `state\settings.txt`.

## Instalace nebo odinstalace se zastavila

Dokud se TabSpace neukončí a všechna okna se nevrátí, nic se nezmění. Zpráva vám řekne, co chybí.

1. **TabSpace je stále spuštěný.** Zkuste kroky 1, 2 a 4 výše a pak akci opakujte.
2. **Některá okna se možná nevrátila na původní místo.** Zkuste krok 3 nebo 5 a pak akci opakujte. Pokud se zpráva objeví znovu, zkontrolujte okna podle předchozí části. Jestli jsou všechna na místě, přejmenujte `state\journal.txt` a zkuste to znovu.

Dokud některé okno nevidíte, nemažte složku aplikace TabSpace. Obsahuje soubory potřebné k jeho návratu.

## Když nastavení brání spuštění

1. Ukončete TabSpace.
2. Přejmenujte složku `state` vedle `tabspace.exe`. Při dalším spuštění vznikne nová složka s výchozím nastavením.
3. Ve staré složce zůstanou skupiny, pravidla a pracovní sady (`state\profiles`). Zkopírujte zpět, co potřebujete.

Poškozený řádek v nastavení nebo v jazykovém souboru se přeskočí a spuštění nebrání.

## Jak vrátit ovládání systému Windows

| Volba, ve výchozím nastavení vypnutá | Kde ji vypnout |
|---|---|
| Alt+Tab otevře přepínač, skupiny na hlavním panelu | Ikona > **Nastavení** > **Přepínač a Windows** > **Vrátit vše systému Windows** |
| Každá obrazovka má vlastní Prostory | Ikona > **Nastavení** > **Prostory** |
| Rohy, okraje a gesta | Ikona > **Nastavení** > **Rohy, okraje a gesta** |
| Spouštět s Windows | Ikona > **Nastavení** > **Obecné** > **Spouštět s Windows** |

## Nahlášení problému

[Nahlaste problém](https://github.com/V1rg1lee/TabSpace/issues/new/choose) a uveďte poslední provedený krok a verzi. Pomůže soubor `state\diagnostic.log`. Obsahuje názvy programů, polohy a časy, ale žádné názvy oken. **Před odesláním si ho přečtěte** a zbytek složky `state` neposílejte.

## Co se zkoušelo

Vynucené ukončení během přetahování, přepínání ploch, režimu celé obrazovky a obnovení pracovní sady. Dále ukončení obou procesů krátce po sobě, simulované odpojení obrazovky a poškozené deníky. Vše s testovacími okny na jednom počítači. Pokud TabSpace **i** ochranný proces skončí ve stejném okamžiku, okna se nevrátí, dokud neprovedete krok 3 nebo 5.
