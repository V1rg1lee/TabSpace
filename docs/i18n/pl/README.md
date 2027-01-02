<!-- Translation of README.md, version 9eb4f4b36dab. The English page prevails. -->
<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../images/readme/pl-dark.svg">
  <img src="../../images/readme/pl-light.svg" width="100%" alt="TabSpace — Karty dla aplikacji w systemie Windows.">
</picture></p>

<p align="center"><strong>Połącz różne aplikacje na jednym pasku kart, podziel widok i przesuwaj okna razem.</strong><br>
Bezpłatny program z otwartym kodem źródłowym · Windows 11 x64 · Bez uprawnień administratora, konta i telemetrii.</p>

<p align="center">
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-setup.exe"><img src="../../images/readme/pl-exe.svg" alt="Pobierz instalator (.exe)"></a>
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-portable.zip"><img src="../../images/readme/pl-zip.svg" alt="Wersja przenośna (.zip)"></a>
</p>

<p align="center"><strong>Wersja alfa · Pliki bez podpisu cyfrowego</strong> · <a href="https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.5">Informacje o wydaniu (v0.6.1-alpha.5)</a> · <a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
<a href="QUICKSTART.md#wymagania"><img src="https://img.shields.io/badge/Windows%2011-x64-4257C9" alt="Windows 11 x64"></a>
<a href="../../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/Rust-475569?logo=rust" alt="Napisano w języku Rust"></a>
<a href="../../../LICENSE"><img src="https://img.shields.io/badge/MIT-147D72" alt="MIT"></a>
<a href="https://github.com/V1rg1lee/TabSpace"><img src="https://img.shields.io/github/stars/V1rg1lee/TabSpace?style=flat&amp;label=%E2%98%85&amp;logo=github" alt="GitHub ★"></a><br>
Podoba Ci się TabSpace? Wesprzyj rozwój projektu gwiazdką na GitHubie.</p>

---

<p align="center"><a href="#możliwości-programu">Funkcje</a> · <a href="#jak-pobrać-program">Pobierz</a> · <a href="QUICKSTART.md">Szybki start</a> · <a href="USER_GUIDE.md">Podręcznik użytkownika</a> · <a href="KNOWN-ISSUES.md">Znane problemy</a> · <a href="#co-dalej">Wszystkie przewodniki</a></p>

<details>
<summary>🌐 Czytaj w 21 językach</summary>

<!-- languages: links to the translated README that exist, and nothing else. The translations do not follow this part. -->
<p align="center"><a href="../../../README.md">English</a> · <a href="../fr/README.md">Français</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../de/README.md">Deutsch</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ko/README.md">한국어</a> · <a href="../nl/README.md">Nederlands</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ru/README.md">Русский</a> · Polski · <a href="../tr/README.md">Türkçe</a> · <a href="../it/README.md">Italiano</a> · <a href="../vi/README.md">Tiếng Việt</a> · <a href="../id/README.md">Bahasa Indonesia</a> · <a href="../uk/README.md">Українська</a> · <a href="../th/README.md">ไทย</a> · <a href="../hi/README.md">हिन्दी</a> · <a href="../cs/README.md">Čeština</a> · <a href="../ar/README.md">العربية</a></p>
<!-- end of the languages -->

</details>

<p align="center"><a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><img src="../../images/readme/demo.svg" width="100%" alt="Obejrzyj pełną prezentację — Mission Control (2:06)"></a><br>
<a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><strong>Obejrzyj pełną prezentację</strong></a> · <em>Animowana prezentacja z dźwiękiem.</em></p>

Masz otwartych dziesięć okien, a na wierzchu ciągle jest nie to, którego szukasz. TabSpace zbiera powiązane okna na jednym pasku kart, **nawet jeśli należą do różnych aplikacji**. Możesz razem przesuwać okna edytora, terminala i dokumentacji, zmieniać ich rozmiar i przenosić je do innej przestrzeni. Każde znajdziesz po nazwie, a wszystkie naraz zobaczysz na jednym ekranie.

- **Okna pozostają zwykłymi oknami.** TabSpace nie wstrzykuje do nich kodu, nie dołącza się do innych programów i nie działa jako administrator. Po zakończeniu programu okna wracają na swoje miejsca.
- **Niewielkie zużycie zasobów.** Jeden program w języku Rust zajmuje 2 MB. Przy jednej grupie używa około 7 MB pamięci prywatnej, a w spoczynku nie powoduje mierzalnego obciążenia. [Wyniki pomiarów](#zużycie-zasobów-w-liczbach).
- **Wszystko zostaje na komputerze.** Nie potrzebujesz konta ani uprawnień administratora. Program nie zawiera kodu sieciowego ani telemetrii. Wersja przenośna nie wymaga instalacji.

> **Wersja alfa.** Sprawdzona tylko na jednym komputerze. Najpierw zapamiętaj, jak wyjść. Skrót **`Ctrl+Alt+Shift+Q`** przywraca położenie wszystkich okien i kończy działanie programu.
> Następnie przeczytaj o [znanych problemach](KNOWN-ISSUES.md).

## Jak pobrać program

Potrzebujesz 64-bitowego systemu Windows 11. Nie są wymagane uprawnienia administratora ani dodatkowe składniki.

Ze [strony wydań](https://github.com/V1rg1lee/TabSpace/releases) pobierz jeden z dwóch plików. Oba zawierają te same programy.

- **Instalator** `TabSpace-0.6.1-alpha.5-win-x64-setup.exe` instaluje program tylko dla Ciebie. Pozwala tworzyć skróty, wybierać opcje, aktualizować program z zachowaniem ustawień i całkowicie go odinstalować.
- **Wersja przenośna** `TabSpace-0.6.1-alpha.5-win-x64-portable.zip`. Rozpakuj archiwum do własnego folderu i uruchom `tabspace.exe`.

Żaden z plików nie ma jeszcze podpisu cyfrowego, więc system Windows może ostrzec przed nieznanym wydawcą. [Szybki start](QUICKSTART.md) opisuje każdy krok, w tym weryfikację pliku. [Wybór wersji, aktualizacja i usuwanie](INSTALL.md)

**Kod źródłowy.** Przygotuj Git, Rust 1.88 lub nowszy i narzędzia C++ programu Visual Studio, a następnie wykonaj polecenia:

```powershell
git clone https://github.com/V1rg1lee/TabSpace.git
cd TabSpace
powershell -ExecutionPolicy Bypass -File .\build.ps1
.\tabspace.exe
```

Obok zegara pojawi się ikona.

## Możliwości programu

### Karty różnych aplikacji

Skrót `Ctrl+Alt+G` zbiera okna na jednym pasku kart. Przeciągnij okno na pasek, aby je dodać, lub kartę poza pasek, aby odłączyć okno. Możesz przypinać karty, nadawać im nazwy i kolory, sortować je, wskazywać je, by zobaczyć podgląd, lub zaznaczać po kilka i przenosić razem. Program pomija aplikacje uruchomione jako administrator. [Karty](../../TABS.md)

![Terminal przeciągany na pasek grupy z edytorem i historią. Podpowiedź wskazuje miejsce docelowe](../../images/real-tabs.png)

### Widok podzielony

Wyświetl od dwóch do ośmiu kart grupy naraz, obok siebie, jedna nad drugą lub w okienkach wewnątrz okienek. Przeciągaj separatory, aby zmienić rozmiary okienek. Grupę nadal można przesuwać w całości. [Widok podzielony](../../LAYOUTS.md)

![Edytor i terminal obok siebie pod wspólnym paskiem kart](../../images/real-split.png)

### Mission Control

Naciśnij `Ctrl+Alt+M`, aby zobaczyć wszystkie przestrzenie, grupy i okna na jednym ekranie z podglądem na żywo. Zacznij pisać, aby wyszukać element, lub przeciągnij grupę do innej przestrzeni. [Możliwości Mission Control](USER_GUIDE.md#mission-control)

| Wszystko na jednym ekranie | Z jednej przestrzeni do drugiej |
|---|---|
| ![Mission Control: przestrzenie u góry, grupa i okno poniżej](../../images/real-mission.png) | ![Okno przenoszone do innej przestrzeni z podpowiedzią wskazującą miejsce docelowe](../../images/real-mission-drag.png) |

### Osobne przestrzenie dla każdego ekranu

System Windows zmienia pulpit na wszystkich ekranach jednocześnie. Dzięki tej opcji **możesz przełączyć przestrzeń na jednym ekranie, pozostawiając drugi bez zmian**. To funkcja eksperymentalna, domyślnie wyłączona. [Instrukcje i ograniczenia](../../SCREEN-SPACES.md)

![Ekran główny przeszedł do przestrzeni „Research”, a drugi pozostał bez zmian](../../images/real-screens.png)

|  | Pulpity systemu Windows | Przestrzenie ekranów |
|---|---|---|
| Kto je tworzy | System Windows. TabSpace przenosi grupy między pulpitami | TabSpace, niezależnie od pulpitów systemu Windows |
| Przełączanie | Wszystkie ekrany razem | Każdy osobno lub wszystkie razem, jeśli je powiążesz |
| Jak przejść | Gest czterema palcami, `Win+Ctrl+arrows`, widok zadań | Mission Control, paleta poleceń, wybrane przez Ciebie skróty lub gesty |
| Pasek zadań i Alt+Tab w systemie Windows | Wyświetlają okna bieżącego pulpitu | Wyświetlają wszystkie okna. Wybór okna przenosi Cię do jego przestrzeni |

### Profile pracy

Zapisz pod wybraną nazwą grupy, położenie okien i układy projektu, aby przywrócić je innego dnia. TabSpace najpierw pokaże, co zmieni położenie. Brakujące aplikacje uruchomi tylko na Twoje życzenie. Niczego nie zamknie, a przywracanie można cofnąć. [Profile pracy](../../WORKSPACES.md)

![Podgląd wyników przywracania przed przeniesieniem okien](../../images/real-workspace.png)

### Wszystko z klawiatury

Skrót `Ctrl+Alt+P` pozwala znaleźć po nazwie polecenie, kartę, grupę, przestrzeń lub profil pracy. Skrót `Ctrl+Alt+S` przełącza grupy i okna. Każdy skrót można zmienić. Do obsługi skryptów służy [wiersz polecenia](../../CLI.md). [Polecenia](../../COMMANDS.md)

| Paleta poleceń | Skróty klawiaturowe |
|---|---|
| ![Zapisany profil pracy znaleziony po nazwie w palecie poleceń](../../images/real-palette.png) | ![Strona, na której można zmienić każdy skrót](../../images/shortcuts-light.png) |

### Funkcje opcjonalne

Domyślnie są wyłączone. Każda ma przycisk pozwalający wrócić do poprzedniego ustawienia.

- **Przełączanie grup skrótem `Alt+Tab`** i **jeden przycisk na pasku zadań dla każdej grupy**. [Przewodnik](../../INTEGRATION.md)
- **Narożniki i krawędzie ekranu, gesty myszy**. [Metody wprowadzania](../../INPUTS.md), [płytka dotykowa](../../GESTURES.md)
- **Reguły** dla nowych okien, np. „Dodawaj terminale do grupy *Development*”. [Reguły](../../WORKSPACES.md)
- **Osobna przestrzeń dla aplikacji pełnoekranowej**, również dla maszyn wirtualnych. **Nie przeprowadzono prób na prawdziwej maszynie wirtualnej**, tylko na jej symulacji. [Szczegóły](../../VIRTUAL-MACHINES.md)

## Cztery pojęcia

|  |  |
|---|---|
| **Karta** | Jedno okno na pasku kart |
| **Grupa** | Okna ze wspólnym paskiem kart, które można przesuwać razem |
| **Przestrzeń** | Miejsce, w którym znajdują się grupy i okna. Może to być pulpit systemu Windows lub [przestrzeń jednego ekranu](../../SCREEN-SPACES.md) |
| **Profil pracy** | Plik z konfiguracją zapisaną pod wybraną nazwą do późniejszego przywrócenia. Nie zawiera samych okien |

## Gdy coś pójdzie nie tak

Aby wyświetlić jedną kartę, TabSpace umieszcza pozostałe okna grupy **tuż poza granicami ekranów**. Nie zamyka ich, nie minimalizuje ani nie ukrywa. Dlatego warto wiedzieć, jak je przywrócić.

|  |  |
|---|---|
| Kończysz działanie programu lub naciskasz `Ctrl+Alt+Shift+Q` | Wszystkie okna wracają na swoje miejsca |
| Awaria TabSpace | Drugi proces, zwany procesem nadzorującym, przywraca okna w ciągu kilku sekund |
| Oba procesy zatrzymują się w tej samej chwili | Okna mogą pozostawać poza ekranem **do czasu**, gdy dwukrotnie klikniesz `restore-windows.cmd` lub ponownie uruchomisz TabSpace |

Te sytuacje sprawdzono na jednym komputerze, używając specjalnie przygotowanych okien testowych. Żaden program nie może zagwarantować więcej. Jak zwykle zapisuj swoją pracę. [Odzyskiwanie krok po kroku](RECOVERY.md)

## Zużycie zasobów w liczbach

Jedna grupa trzech okien na jednym komputerze, 28 grudnia 2026 r. Każdy program uruchomiono dwukrotnie, na zmianę.

|  | TabSpace 0.5.4 | WindowTabs 2026.11.20 |
|---|---|---|
| Pamięć prywatna | 6,7 / 6,8 MB | 39,1 / 39,4 MB |
| Mediana czasu od kliknięcia karty do aktywacji okna | 9,5 / 9,0 ms | 25,7 / 26,0 ms |
| Mediana czasu od kliknięcia karty do zmiany obrazu na ekranie | 45,7 / 45,7 ms | 177 / 175 ms |
| Odstęp między okienkami przy przeciąganiu za pasek tytułu jednego z nich w widoku podzielonym, 95. percentyl | 22 / 22 px | **14 / 14 px** |

Zachowaj ostrożność przy porównywaniu wyników. Dotyczą wcześniejszej wersji. Wersję 0.6.1-alpha.5 [porównano tylko z poprzednią](../../BENCHMARKS.md#security-and-performance-work-061-alpha5), na innych ekranach (6,9 MB, 62,1 ms do zmiany obrazu). [WindowTabs](https://github.com/leafOfTree/WindowTabs) ma funkcje niedostępne w TabSpace, a w zużyciu pamięci uwzględniono środowisko uruchomieniowe .NET. Na innym komputerze wyniki będą inne. [Metoda i pełne wyniki](../../BENCHMARKS.md)

## Co dalej

| Korzystanie z programu |  |
|---|---|
| Pierwsze kroki | [Szybki start](QUICKSTART.md) · [Instalacja, aktualizacja i usuwanie](INSTALL.md) · [Podręcznik użytkownika](USER_GUIDE.md) · [Odzyskiwanie](RECOVERY.md) · [Znane problemy](KNOWN-ISSUES.md) |
| Organizacja okien | [Karty](../../TABS.md) · [Widok podzielony](../../LAYOUTS.md) · [Profile pracy i reguły](../../WORKSPACES.md) · [Przestrzenie ekranów](../../SCREEN-SPACES.md) · [Maszyny wirtualne](../../VIRTUAL-MACHINES.md) |
| Sterowanie | [Polecenia](../../COMMANDS.md) · [Skróty, narożniki i krawędzie](../../INPUTS.md) · [Płytka dotykowa](../../GESTURES.md) · [Przełącznik, Alt+Tab i pasek zadań](../../INTEGRATION.md) · [Wiersz polecenia](../../CLI.md) |

| O projekcie |  |
|---|---|
| Stan projektu | [Bieżący stan](../../STATUS.md) · [Zgodność](../../COMPATIBILITY.md) · [Pomiary](../../BENCHMARKS.md) · [Gotowość wersji alfa](../../READINESS.md) |
| Jak to działa | [Architektura](../../../ARCHITECTURE.md) · [Format profili pracy](../../PROFILES.md) |
| Rozwój | [Plany](../../../ROADMAP.md) · [Historia zmian](../../../CHANGELOG.md) |

## Dołącz do projektu

[Gwiazdka na GitHubie pomaga też innym odkryć TabSpace.](https://github.com/V1rg1lee/TabSpace)

[Zgłoś problem lub pomysł](https://github.com/V1rg1lee/TabSpace/issues/new/choose) · [Współpraca, kompilacja i testy](../../../CONTRIBUTING.md) · [Zgłoś problem z zabezpieczeniami](../../../SECURITY.md)

**Pomóż w tłumaczeniu.** Interfejs powstaje po angielsku. Aby dodać język, wystarczy jeden plik tekstowy. Nie trzeba ponownie kompilować programu. [Jak tłumaczyć](../../../TRANSLATING.md)

## Licencja

[MIT](../../../LICENSE) pozwala swobodnie używać, zmieniać i udostępniać program pod warunkiem zachowania informacji o prawach autorskich. Program jest dostarczany bez gwarancji. [Informacje o składnikach innych autorów](../../../THIRD-PARTY-NOTICES.txt) w plikach wykonywalnych.
