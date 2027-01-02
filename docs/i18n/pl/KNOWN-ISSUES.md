<!-- Translation of docs/KNOWN-ISSUES.md, version fe40c7fc5755. The English page prevails. -->
# Znane problemy w wersji 0.6.1-alpha.5

To wersja alfa, z której korzysta niewiele osób. Sprawdzono ją na **jednym komputerze** (Windows 11, kompilacja 26300, dwa ekrany z ustawieniami 120 i 96 dpi). Zapamiętaj, [jak zakończyć program](RECOVERY.md), i jak zwykle zapisuj swoją pracę.

## Co może pójść nie tak

|  |  |
|---|---|
| Program bez podpisu cyfrowego | Ani instalator, ani TabSpace nie mają certyfikatu. Przy pierwszym uruchomieniu SmartScreen może wyświetlić ostrzeżenie, a inteligentna kontrola aplikacji może zablokować uruchomienie |
| Instalator | Testy automatyczne na komputerach GitHub (Windows Server 2025, jeden ekran) oraz ręczna próba jednej osoby w systemie Windows 11 |
| Windows 10, ARM i inne kompilacje systemu Windows 11 | Nie sprawdzono |
| Kilka ekranów | Tylko 120 i 96 dpi. Nowości z 0.6.1-alpha.4 i alpha.5 wypróbowano na jednym ekranie |
| Rzeczywiste ponowne uruchomienie systemu Windows z odtworzeniem grup | Raz zadziałało: po ponownym uruchomieniu otwarto aplikacje i ich grupa wróciła. Próby nie powtórzono. Nie sprawdzono uruchamiania TabSpace wraz z systemem Windows |
| Minimalizowanie grupy | Działa w codziennym użyciu na jednym komputerze. Ostatnia poprawka jest prawdopodobna, ale nie pewna |
| Aktualizacja systemu Windows | Przenoszenie grup do innych przestrzeni korzysta z nieudokumentowanych interfejsów systemu Windows. Jeśli się zmienią, przenoszenie przestanie działać. Karty będą nadal działać |
| Jednoczesne zatrzymanie TabSpace i procesu nadzorującego | Okna mogą pozostać poza ekranem do czasu uruchomienia `restore-windows.cmd` lub ponownego uruchomienia programu |
| Tuż po otwarciu menu Start | Jeśli klikniesz kartę przed upływem jednej dziesiątej sekundy, kliknięcie może trafić do menu |
| Jeden cień (na początku włączony), karty z własnym rozmiarem | Sprawdzono z oknami testowymi, tylko na jednym ekranie. Karty, które nie są pokazane, czekają poza ekranami: jeśli pasek zadań lub sama aplikacja zamknie tam kartę, aplikacja może następnym razem otworzyć się poza widokiem. Zamknij ją raczej z paska kart |
| Awaria TabSpace przy włączonych osobnych przestrzeniach ekranów | Test powiódł się tylko 2 razy na 5, przyczyna nieznana, i od tego czasu nie był powtarzany: wymaga dwóch ekranów. Jeśli okno pozostaje niewidoczne, skorzystaj z [instrukcji odzyskiwania](RECOVERY.md) |
| Otwieranie aplikacji w grupie za pomocą `+` | Raz podczas testów okno otworzyło się poza grupą. Przyczyna nieznana |
| Opóźnienie paska kart o 0,2 s | Zdarzyło się raz i nie powtórzyło. Przyczyna nieznana |
| Szybka zmiana rozmiaru widoku podzielonego z czterema lub większą liczbą okienek | Przy separatorach na chwilę widać tło (w 13% klatek przy czterech okienkach, w 32% przy ośmiu), a w aplikacjach wolniej odświeżających obraz pojawiają się puste obszary |
| Pliki upuszczone na kartę folderu | Wypróbowano tylko z Eksploratorem plików na jednym komputerze. Jeśli nie uda się znaleźć folderu, nic się nie dzieje, a pliki zostają na miejscu |
| Okienka w okienkach, stosy, warunki reguł, gesty z kilku ruchów | Wypróbowano tylko z oknami testowymi, na jednym ekranie |
| Gra na pełnym ekranie | TabSpace ją pomija. Nie testowano gier z zabezpieczeniami przed oszukiwaniem |
| Przeglądarka na pełnym ekranie z własną przestrzenią | Nie sprawdzono w przeglądarkach Chrome, Edge ani Firefox. Sprawdzono film w VS Code |
| Narrator i inne czytniki ekranu | Pasek kart jest odczytywany jako jeden tekst. W Mission Control odczytywany jest tylko zaznaczony element |

## Domyślnie wyłączone

Te funkcje zmieniają działanie systemu Windows lub były rzadziej testowane. Działają dopiero po włączeniu. [Każdą można wyłączyć](RECOVERY.md#jak-oddać-sterowanie-systemowi-windows).

- **Przestrzenie ekranów** i **przestrzenie aplikacji pełnoekranowych** to funkcje eksperymentalne. System Windows ich nie oferuje, więc TabSpace symuluje je, przesuwając okna poza ekrany. Pasek zadań i Alt+Tab systemu Windows nadal pokazują wszystkie okna. Odłączenie ekranu tylko symulowano, nie odłączano go fizycznie.
- **Maszyny wirtualne** są rozpoznawane po nazwie programu. **Nie testowano prawdziwych maszyn VirtualBox, VMware, Hyper-V ani rzeczywistych sesji zdalnych.**
- Obsługa **Alt+Tab** przez TabSpace i **jeden przycisk na grupę** na pasku zadań.
- Narożniki, krawędzie, gesty, reguły automatyczne i uruchamianie wraz z systemem Windows.
- **Każda karta zachowuje własny rozmiar**.

## Na początku włączone, choć mało wypróbowane

- **Układy po wskazaniu przycisku Maksymalizuj**: układy systemu Windows 11 są eksperymentalne. Układy TabSpace można wybrać w **Ustawienia** > **Wygląd**.
- **Zachowaj jeden cień wokół grupy**, **Upuszczanie plików na karcie folderu**: **Ustawienia** > **Grupy**.

## Świadome ograniczenia

- **Aplikacje uruchomione jako administrator**: System Windows nie pozwala TabSpace przenosić ich okien, więc są pomijane.
- Snap Assist w systemie Windows proponuje też inne karty grupy.
- Profil pracy nie odróżnia dwóch okien tej samej przeglądarki. Informuje o tym przed wykonaniem działania.

## Języki

Interfejs jest dostępny po angielsku i w dwudziestu tłumaczeniach. Sprawdzono je automatycznie i obejrzano na jednym komputerze, ale **nie przeczytał ich jeszcze żaden rodzimy użytkownik języka**. [Poprawki są mile widziane](../../../TRANSLATING.md). Nazwy klawiszy pozostają po angielsku. W języku arabskim interfejs jest ułożony od prawej do lewej; wypróbowano go tylko z oknami testowymi, bez klawiatury arabskiej.

## Więcej informacji

[Zgodność poszczególnych aplikacji](../../COMPATIBILITY.md) · [Stan i priorytety](../../STATUS.md) · [Pomiary](../../BENCHMARKS.md)
