<!-- Translation of docs/INSTALL.md, version 8cb987653b42. The English page prevails. -->
# Instalacja, aktualizacja i usuwanie

Obie wersje zawierają te same dwa programy i wymagają 64-bitowego systemu Windows 11. Żadna nie wymaga uprawnień administratora.

|  | Instalator | Wersja przenośna |
|---|---|---|
| Plik | `TabSpace-<version>-win-x64-setup.exe` | `TabSpace-<version>-win-x64-portable.zip` |
| Zastosowanie | Dla większości użytkowników | Na pendrive, na próbę lub na komputer, na którym nie wolno nic instalować |
| Lokalizacja | `%LocalAppData%\Programs\TabSpace` lub wybrany folder | Folder, do którego rozpakujesz archiwum |
| Skróty i uruchamianie wraz z systemem Windows | Wybierasz podczas instalacji | Autostart można włączyć w TabSpace: **Ustawienia** > **Ogólne** |
| Ustawienia | W folderze `state` obok programu | Tak samo |
| Aktualizacja | Uruchom instalator nowej wersji | Zastąp pliki, zachowując `state` |
| Usuwanie | **Ustawienia > Aplikacje > Zainstalowane aplikacje** | Usuń folder |

Żadna wersja nie ma podpisu cyfrowego, więc system Windows może ostrzec przed nieznanym wydawcą. [Co zrobić w takiej sytuacji](QUICKSTART.md#2-uruchom-program). Nie wyłączaj w tym celu zabezpieczeń systemu Windows.

## Instalator

Najpierw wybierz język instalatora. Język programu TabSpace wybierzesz na jednej z kolejnych stron.

Wskaż folder, a następnie wybierz ustawienia początkowe.

- **Standardowe (zalecane)**. Karty, widok podzielony, Mission Control i skróty klawiaturowe. `Alt+Tab` i pasek zadań działają jak zwykle w systemie Windows.
- **Rozszerzone**. Te same funkcje, a dodatkowo `Alt+Tab` pokazuje grupy i każda grupa ma jeden przycisk na pasku zadań.

![Strona instalatora z wyborem ustawień początkowych](../../images/installer.png)

Na kolejnej stronie możesz osobno ustawić skróty, uruchamianie wraz z systemem Windows, `Alt+Tab`, pasek zadań i eksperymentalną funkcję [Przestrzenie ekranów](../../SCREEN-SPACES.md), domyślnie wyłączoną w obu wariantach. Wszystkie opcje możesz później zmienić w oknie **Ustawienia** programu TabSpace. Instalator nie pyta o [przestrzeń dla aplikacji pełnoekranowych](../../SCREEN-SPACES.md), ponieważ wymaga ona wybrania aplikacji w TabSpace.

Instalator nie dodaje usług ani sterowników, nie instaluje niczego dla innych użytkowników komputera i nie wymaga ponownego uruchomienia systemu.

## Aktualizacja

Uruchom instalator nowej wersji. Zachowa folder, ustawienia, grupy, profile pracy, język i wybrane opcje bez ponownego pytania. Za każdym razem trzeba wybrać tylko język samego instalatora.

Jeśli TabSpace działa, najpierw przywróci położenie okien i zakończy działanie, tak jak po naciśnięciu `Ctrl+Alt+Shift+Q`. Instalator sprawdzi, czy to się udało. W razie niepowodzenia **niczego nie zmieni** i nie wymusi zamknięcia TabSpace. Przy następnym uruchomieniu grupy powstaną ponownie.

## Usuwanie

Wybierz **Ustawienia > Aplikacje > Zainstalowane aplikacje > TabSpace > Odinstaluj**. TabSpace przywróci położenie wszystkich okien i zakończy działanie. Jeśli istnieje ryzyko, że jakieś okno nadal jest poza ekranem, odinstalowywanie zostanie wstrzymane, a pliki potrzebne do odzyskania okna pozostaną na miejscu. Zobacz [Odzyskiwanie](RECOVERY.md).

Ustawienia, grupy i profile pracy pozostaną na dysku, chyba że wybierzesz ich usunięcie. Po ponownej instalacji w tym samym folderze program je odnajdzie. Pliki, których nie utworzył TabSpace, nigdy nie są usuwane.

## Obie wersje na jednym komputerze

Niezależnie od wersji w danej chwili może działać tylko jedna kopia TabSpace. Uruchomienie drugiej otworzy w pierwszej listę okien, które można zgrupować.

Instalator pozostawia wersję przenośną wraz z ustawieniami na miejscu i nie pozwala jej zastąpić. Aby przenieść ustawienia, zakończ działanie TabSpace i skopiuj **folder `state`** z wersji przenośnej do folderu wersji zainstalowanej. W kopii, której chcesz używać, włącz opcję **Uruchamiaj wraz z systemem Windows**. Obie kopie mają wspólny wpis autostartu w systemie Windows.

## Instalacja bez pytań

| Opcja instalatora | Znaczenie |
|---|---|
| `/VERYSILENT /SUPPRESSMSGBOXES` | Instalacja bez wyświetlania okna. Kod 0 oznacza powodzenie, inny kod oznacza brak zmian |
| `/DIR="C:\My folder"` | Folder docelowy |
| `/TASKS="startmenu,desktop,startup,alttab,taskbar,screenspaces"` | Przy pierwszej instalacji włącz tylko wymienione opcje |
| `/LANG=en` | Język |
| `/LOG="file"` | Zapisz wykonane czynności w dzienniku. Zawiera on ścieżki z Twojego komputera |

Dezinstalator `unins000.exe` w folderze TabSpace obsługuje też pierwszą i ostatnią opcję z tabeli oraz `/REMOVESETTINGS=yes`.
