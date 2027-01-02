<!-- Translation of docs/RECOVERY.md, version 56d4efacdf8b. The English page prevails. -->
# Odzyskiwanie

Aby pokazać jedną kartę, TabSpace przenosi pozostałe okna grupy tuż poza granice ekranów. Są to zwykłe okna aplikacji, które działają dalej nawet po zatrzymaniu TabSpace. Okno poza ekranem pozostanie jednak niewidoczne, dopóki nie wróci na miejsce. Przy zamykaniu programu okna przywraca TabSpace, a w razie awarii robi to drugi proces, zwany procesem nadzorującym. Poniżej opisano, co zrobić, gdy to nie wystarczy.

## Wypróbuj po kolei

|  | Co zrobić | Co się stanie |
|---|---|---|
| 1 | Naciśnij **`Ctrl+Alt+Shift+Q`** | Wszystkie okna wrócą na swoje miejsca, a TabSpace zakończy działanie |
| 2 | Z menu ikony obok zegara wybierz **Przywróć wszystko i zakończ** | Ten sam efekt |
| 3 | Jeśli używasz wersji zainstalowanej, w menu Start wybierz **Przywróć położenie okien (TabSpace)**. Możesz też dwukrotnie kliknąć **`restore-windows.cmd`** w folderze programu lub wykonać `.\tabspace.exe restore` | To samo polecenie wywołane z zewnątrz. Jeśli TabSpace już nie działa lub nie odpowie w ciągu trzech sekund, położenie okien zostanie przywrócone na podstawie dziennika odzyskiwania |
| 4 | Zakończ proces `tabspace.exe` w Menedżerze zadań (`Ctrl+Shift+Esc`) | Proces nadzorujący przywróci okna w ciągu kilku sekund |
| 5 | Ponownie uruchom `tabspace.exe` i zakończ program | Przy uruchamianiu program przywróci okna, które pozostały poza ekranem po nieoczekiwanym zakończeniu pracy |

Jeśli nie widać tylko okien z innych przestrzeni danego ekranu, w menu ikony wybierz **Pokaż okna ze wszystkich przestrzeni**. TabSpace będzie nadal działać.

## Co zrobić, jeśli nadal nie widać okna

Możesz użyć samego systemu Windows bez TabSpace.

1. Przełącz się na okno za pomocą `Alt+Tab` lub kliknij jego przycisk na pasku zadań.
2. Naciśnij `Win+Shift+←` lub `Win+Shift+→`, aby przenieść aktywne okno na inny ekran. Skrót `Win+↑` maksymalizuje okno.
3. Naciśnij `Win+Tab`, aby sprawdzić, czy okno nie jest na innym pulpicie.

Jeśli aplikacja sama zakończyła działanie, nie ma jej już na pasku zadań. TabSpace zamyka okno tylko na Twoje polecenie.

## Po ponownym uruchomieniu komputera

Poprzednie okna jak zwykle znikają. Grupy powstaną ponownie po otwarciu tych samych aplikacji. Aby temu zapobiec, wpisz `regroup = no` w pliku `state\settings.txt`.

## Wstrzymanie instalacji lub odinstalowywania

Żadne zmiany nie zostaną wprowadzone, dopóki TabSpace nie zakończy działania i wszystkie okna nie wrócą na miejsce. Komunikat wskaże, który warunek nie został spełniony.

1. **TabSpace nadal działa**. Wykonaj kroki 1, 2 i 4 powyżej, a następnie spróbuj ponownie.
2. **Niektóre okna mogły nie wrócić na swoje miejsca**. Wykonaj krok 3 lub 5 i spróbuj ponownie. Jeśli komunikat pojawi się ponownie, sprawdź okna zgodnie z wcześniejszym opisem. Jeśli wszystkie są na miejscu, zmień nazwę pliku `state\journal.txt` i spróbuj jeszcze raz.

Nie usuwaj folderu TabSpace, gdy jakiekolwiek okno jest poza ekranem. Folder zawiera pliki potrzebne do jego odzyskania.

## Ustawienia uniemożliwiające uruchomienie

1. Zakończ działanie TabSpace.
2. Zmień nazwę folderu `state` obok `tabspace.exe`. Przy następnym uruchomieniu powstanie nowy folder z ustawieniami domyślnymi.
3. W starym folderze pozostaną grupy, reguły i profile pracy (`state\profiles`). Skopiuj z powrotem potrzebne elementy.

Uszkodzony wiersz w pliku ustawień lub pliku językowym zostanie pominięty i nie przeszkodzi w uruchomieniu programu.

## Jak oddać sterowanie systemowi Windows

| Opcja (domyślnie wyłączona) | Gdzie ją wyłączyć |
|---|---|
| Alt+Tab otwiera przełącznik, grupy na pasku zadań | Menu ikony > **Ustawienia** > **Przełącznik i Windows** > **Oddaj sterowanie systemowi Windows** |
| Każdy ekran ma własne przestrzenie | Menu ikony > **Ustawienia** > **Przestrzenie** |
| Narożniki, krawędzie i gesty | Menu ikony > **Ustawienia** > **Narożniki, krawędzie i gesty** |
| Uruchamiaj wraz z systemem Windows | Menu ikony > **Ustawienia** > **Ogólne** > **Uruchamiaj wraz z systemem Windows** |

## Zgłoś problem

[Utwórz zgłoszenie](https://github.com/V1rg1lee/TabSpace/issues/new/choose) i podaj ostatnią wykonaną czynność oraz wersję programu. Pomocny będzie plik `state\diagnostic.log`. Zawiera nazwy programów, położenia i godziny, ale nie tytuły okien. **Przeczytaj go przed wysłaniem** i nie wysyłaj pozostałych plików z folderu `state`.

## Co sprawdzono

Na jednym komputerze z oknami testowymi sprawdzono wymuszone zakończenie działania podczas przeciągania, zmiany pulpitu, pracy na pełnym ekranie i przywracania profilu pracy. Sprawdzono także zakończenie obu procesów jeden po drugim, symulowane odłączenie ekranu i uszkodzone dzienniki. Jeśli TabSpace **i** proces nadzorujący zatrzymają się dokładnie w tej samej chwili, okna wrócą dopiero po wykonaniu kroku 3 lub 5.
