<!-- Translation of docs/QUICKSTART.md, version 34787ed9a89c. The English page prevails. -->
# Szybki start

Od pobrania programu do utworzenia pierwszej grupy wystarczy dziesięć minut. Nie musisz znać się na programowaniu.

## Wymagania

- **64-bitowy system Windows 11** na komputerze z procesorem Intel lub AMD. Nie testowano systemu Windows 10 ani procesorów ARM.
- To wszystko. Nie potrzebujesz uprawnień administratora, pakietu Visual C++ ani konta.

TabSpace to **wersja alfa sprawdzona na jednym komputerze**. Przed pierwszą próbą zapisz swoją pracę i przeczytaj o [znanych problemach](KNOWN-ISSUES.md).

## 1. Pobierz program

1. Otwórz [stronę wydań](https://github.com/V1rg1lee/TabSpace/releases). Projekt udostępnia pliki tylko tam. Pobierz `SHA256SUMS.txt` i jeden z poniższych plików. Oba zawierają te same programy.
   - `TabSpace-<version>-win-x64-setup.exe` to **instalator** dla większości użytkowników.
   - `TabSpace-<version>-win-x64-portable.zip` to **wersja przenośna**, która niczego nie instaluje. [Którą wybrać?](INSTALL.md)
2. **Sprawdź plik.** W folderze z pobranym plikiem kliknij prawym przyciskiem myszy puste miejsce, wybierz **Otwórz w Terminalu** i wykonaj polecenie:

   ```powershell
   Get-FileHash .\TabSpace-*
   ```

   Wynik musi być taki sam jak w `SHA256SUMS.txt`, z pominięciem wielkości liter. Jeśli się różni, usuń pobrany plik.
3. Tylko wersja przenośna. Kliknij archiwum prawym przyciskiem myszy i wybierz **Wyodrębnij wszystkie…**. Wskaż własny folder, np. `Documents\TabSpace`. Nie wybieraj `Program Files`, ponieważ TabSpace zapisuje ustawienia obok programu.

## 2. Uruchom program

- **Instalator**. Kliknij go dwukrotnie i postępuj zgodnie z instrukcjami. W razie wątpliwości pozostaw ustawienia **Standardowe (zalecane)**. Wszystko możesz później zmienić.
- **Wersja przenośna**. W rozpakowanym folderze kliknij dwukrotnie `tabspace.exe`.

Obok zegara pojawi się ikona. Czasem widać ją dopiero po kliknięciu strzałki `^`. Przeciągnij ikonę obok zegara, aby była zawsze widoczna.

**System Windows może ostrzec przed nieznanym wydawcą**, ponieważ program nie ma podpisu cyfrowego. Jeśli weryfikacja pliku powiodła się, wybierz **Więcej informacji**, a następnie **Uruchom mimo to**. Jeśli komputer nie daje wyboru ze względu na inteligentną kontrolę aplikacji lub zasady organizacji, nie można na nim uruchomić TabSpace. Nie wyłączaj w tym celu zabezpieczeń systemu Windows.

## 3. Zapamiętaj, jak wyjść

| Cel | Co zrobić |
|---|---|
| Przywrócić położenie wszystkich okien i wyjść | Naciśnij **`Ctrl+Alt+Shift+Q`** lub w menu ikony wybierz **Przywróć wszystko i zakończ** |
| To samo, gdy nic nie odpowiada | W menu Start wybierz **Przywróć położenie okien (TabSpace)** lub uruchom `restore-windows.cmd` obok `tabspace.exe` |

W obu przypadkach aplikacje pozostaną otwarte. Więcej informacji znajdziesz w sekcji [Odzyskiwanie](RECOVERY.md).

## 4. Utwórz grupę

1. Otwórz dwa lub trzy okna, np. przeglądarkę, folder i dokument tekstowy.
2. Naciśnij **`Ctrl+Alt+G`**. Wybierz okna strzałkami i klawiszem Space, a następnie naciśnij Enter.
3. Nad oknami pojawi się pasek z kartą dla każdego okna. Kliknij kartę lub przełączaj karty skrótami `Ctrl+Alt+→` i `Ctrl+Alt+←`.

Przeciągnij grupę za pasek kart. Wszystkie okna przesuną się razem. Wypróbuj też inne działania.

| Cel | Co zrobić |
|---|---|
| Dodać okno | Przeciągnij je za pasek tytułu na pasek kart |
| Odłączyć okno | Przeciągnij jego kartę poza pasek |
| Zobaczyć dwa okna naraz | Przeciągnij kartę nad jej okno, blisko krawędzi. Gdy obszar podświetli się na niebiesko, zwolnij przycisk myszy. Włączy się [widok podzielony](../../LAYOUTS.md) |
| Zobaczyć więcej opcji | Kliknij kartę prawym przyciskiem myszy |

![Terminal przeciągany na pasek kart grupy. Podpowiedź wskazuje miejsce docelowe](../../images/real-tabs.png)

## 5. Zobacz wszystko

Naciśnij **`Ctrl+Alt+M`**, aby otworzyć Mission Control. U góry widać przestrzenie, a poniżej ich grupy i okna. Kliknij element, aby do niego przejść, lub przeciągnij go do innej przestrzeni. Zacznij pisać, aby wyszukać element. Naciśnij `Escape`, aby zamknąć widok.

| Klawisze |  |
|---|---|
| `Ctrl+Alt+P` | Paleta poleceń. Wpisz, co chcesz zrobić |
| `Ctrl+Alt+S` | Przełącznik. Grupy i okna, począwszy od ostatnio używanych |

Każdy skrót możesz zmienić. W menu ikony wybierz **Ustawienia** > **Skróty klawiaturowe**. Aby zmienić język, wybierz **Ustawienia** > **Ogólne** > **Język**.

## Funkcje domyślnie wyłączone

W menu ikony > **Ustawienia** możesz włączyć przełączanie grup skrótem `Alt+Tab`, jeden przycisk na pasku zadań dla każdej grupy, narożniki, krawędzie i gesty, reguły automatyczne, niezależne przestrzenie ekranów, przestrzeń dla aplikacji pełnoekranowych oraz uruchamianie wraz z systemem Windows. [Działanie i ograniczenia poszczególnych funkcji](KNOWN-ISSUES.md#domyślnie-wyłączone)

## Usuwanie

- **Wersja zainstalowana**. W systemie Windows wybierz **Ustawienia > Aplikacje > Zainstalowane aplikacje > TabSpace > Odinstaluj**. Program zapyta, czy usunąć także ustawienia.
- **Wersja przenośna**. Jeśli opcja **Ustawienia** > **Ogólne** > **Uruchamiaj wraz z systemem Windows** jest włączona, wyłącz ją. Zakończ program skrótem `Ctrl+Alt+Shift+Q`, a następnie usuń folder. W podfolderze `state` znajdują się ustawienia i profile pracy. Zachowaj kopię, jeśli mogą się przydać.

[Więcej informacji](INSTALL.md#usuwanie)

## Gdy coś nie działa

Jeśli okna zniknęły z ekranu, przeczytaj sekcję [Odzyskiwanie](RECOVERY.md), a następnie [zgłoś problem](https://github.com/V1rg1lee/TabSpace/issues/new/choose). Opisz ostatnią czynność, podaj wersję z nazwy pliku i napisz, co było widać. Nie dołączaj prywatnych zrzutów ekranu ani tytułów dokumentów.

Dalej: [Podręcznik użytkownika](USER_GUIDE.md).
