<!-- Translation of docs/QUICKSTART.md, version 34787ed9a89c. The English page prevails. -->
# Rychlý start

Od stažení k první skupině za deset minut. Nemusíte umět programovat.

## Co potřebujete

- **64bitový systém Windows 11** na procesoru Intel nebo AMD. Windows 10 ani ARM jsme nezkoušeli.
- Nic dalšího. Nepotřebujete oprávnění správce, balíček Visual C++ ani účet.

TabSpace je **alfa verze vyzkoušená na jediném počítači**. Před prvním použitím si uložte práci a projděte [známé problémy](KNOWN-ISSUES.md).

## 1. Stažení

1. Otevřete stránku [vydání](https://github.com/V1rg1lee/TabSpace/releases). Projekt nikde jinde soubory nezveřejňuje. Stáhněte si `SHA256SUMS.txt` a jeden z následujících souborů. Oba obsahují stejné programy.
   - `TabSpace-<version>-win-x64-setup.exe` je **instalační program** vhodný pro většinu uživatelů.
   - `TabSpace-<version>-win-x64-portable.zip` je **přenosná verze**, která nic neinstaluje. [Kterou vybrat?](INSTALL.md)
2. **Ověřte soubor.** Ve složce se souborem klikněte pravým tlačítkem na prázdné místo, vyberte **Otevřít v Terminálu** a zadejte:

   ```powershell
   Get-FileHash .\TabSpace-*
   ```

   Výsledek se musí shodovat s údajem v `SHA256SUMS.txt`. Na velikosti písmen nezáleží. Pokud se liší, soubor odstraňte.
3. Jen u přenosné verze klikněte pravým tlačítkem na archiv, vyberte **Extrahovat vše…** a zvolte vlastní složku, například `Documents\TabSpace`. Nepoužívejte `Program Files`. TabSpace ukládá nastavení do své složky.

## 2. Spuštění

- **Instalační program** spusťte dvojitým kliknutím a postupujte podle pokynů. Pokud váháte, ponechte volbu **Standardní**. Vše můžete později změnit.
- **Přenosnou verzi** spusťte dvojitým kliknutím na `tabspace.exe` v rozbalené složce.

U hodin se objeví ikona. Někdy je schovaná pod šipkou `^`. Přetáhněte ji ven, aby byla stále vidět.

**Windows může upozornit na neznámého vydavatele**, protože program není podepsaný. Pokud ověření souboru dopadlo dobře, vyberte **Další informace** a pak **Přesto spustit**. Pokud počítač spuštění bez možnosti volby zablokuje (Inteligentní řízení aplikací nebo firemní zásady), TabSpace na něm nelze spustit. Nevypínejte kvůli tomu ochranu Windows.

## 3. Jak bezpečně skončit

| Cíl | Postup |
|---|---|
| Vrátit všechna okna a ukončit TabSpace | **`Ctrl+Alt+Shift+Q`** nebo ikona > **Vše obnovit a ukončit** |
| Totéž, když nic nereaguje | Nabídka Start > **Vrátit okna na původní místo (TabSpace)** nebo `restore-windows.cmd` vedle `tabspace.exe` |

V obou případech zůstanou vaše aplikace otevřené. Podrobnosti najdete v části [Obnovení](RECOVERY.md).

## 4. Vytvoření skupiny

1. Otevřete dvě nebo tři okna, například prohlížeč, složku a textový dokument.
2. Stiskněte **`Ctrl+Alt+G`**. Šipkami a klávesou Space vyberte okna a stiskněte Enter.
3. Nad okny se objeví lišta s kartou pro každé okno. Klikněte na kartu nebo použijte `Ctrl+Alt+→` a `Ctrl+Alt+←`.

Přetáhněte skupinu za lištu. Všechna její okna se přesunou společně. Pak zkuste následující možnosti.

| Cíl | Postup |
|---|---|
| Přidat okno | Přetáhněte okno za záhlaví na lištu. |
| Oddělit okno | Přetáhněte jeho kartu mimo lištu. |
| Vidět dvě okna najednou | Přetáhněte kartu nad její okno k jednomu z okrajů. Až místo zmodrá, kartu pusťte. Zapne se [rozdělené zobrazení](../../LAYOUTS.md). |
| Další možnosti | Klikněte na kartu pravým tlačítkem. |

![Terminál přetažený na lištu skupiny. Popisek ukazuje, kam se zařadí.](../../images/real-tabs.png)

## 5. Přehled všech oken

Zkratkou **`Ctrl+Alt+M`** otevřete Mission Control. Nahoře uvidíte Prostory, pod nimi skupiny a okna. Kliknutím na položku na ni přejdete. Můžete ji přetáhnout do jiného Prostoru nebo začít psát a hledat. Klávesou `Escape` přehled zavřete.

| Klávesy |  |
|---|---|
| `Ctrl+Alt+P` | Paleta příkazů. Napište, co chcete udělat. |
| `Ctrl+Alt+S` | Přepínač. Skupiny a okna od naposledy použitých. |

Každou zkratku lze změnit přes ikonu > **Nastavení** > **Klávesové zkratky**. Jazyk změníte přes ikonu > **Nastavení** > **Obecné** > **Jazyk**.

## Funkce, které si zapnete sami

Přepínání skupin pomocí `Alt+Tab`, jedno tlačítko na hlavním panelu pro každou skupinu, rohy, okraje a gesta, automatická pravidla, vlastní Prostory pro každou obrazovku, Prostor pro režim celé obrazovky a spouštění s Windows. Najdete je přes ikonu > **Nastavení**. [Co která funkce dělá a jaká má omezení](KNOWN-ISSUES.md#ve-výchozím-nastavení-vypnuto)

## Odebrání

- U **nainstalované verze** ve Windows otevřete **Nastavení > Aplikace > Nainstalované aplikace > TabSpace > Odinstalovat**. Program se zeptá, jestli chcete odstranit i nastavení.
- U **přenosné verze** vypněte **Nastavení** > **Obecné** > **Spouštět s Windows**, pokud jste tuto volbu zapnuli. Ukončete TabSpace pomocí `Ctrl+Alt+Shift+Q` a odstraňte složku. Obsahuje i vaše nastavení a pracovní sady v podsložce `state`. Pro případ, že se k programu vrátíte, si uschovejte kopii.

[Podrobnosti](INSTALL.md#odinstalace)

## Když něco nefunguje

Pokud okna nevidíte, přečtěte si část [Obnovení](RECOVERY.md). Pak [nahlaste problém](https://github.com/V1rg1lee/TabSpace/issues/new/choose). Uveďte poslední krok, verzi (v názvu souboru) a co jste viděli. Nepřikládejte snímky osobní plochy ani názvy dokumentů.

Dále pokračujte na stránku [Uživatelská příručka](USER_GUIDE.md).
