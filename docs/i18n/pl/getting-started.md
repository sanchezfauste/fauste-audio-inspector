# Pierwsze kroki

## Instalacja {#install}

Pobierz pakiet dla swojego systemu ze strony
[wydań](https://github.com/sanchezfauste/fauste-audio-inspector/releases)
projektu, gdy pojawi się wydanie. Do tego czasu możesz [zbudować program z kodu
źródłowego](https://github.com/sanchezfauste/fauste-audio-inspector#build-from-source).

Każdy pakiet zawiera okno, polecenie `fauste-inspect` i licencje. Żaden nie
ustawia się jako program, który otwiera twoją muzykę. Obok każdego pliku jest
`.sha256`. Aby sprawdzić pobrany plik, uruchom `sha256sum -c <file>.sha256` w
Linuksie albo `shasum -a 256 -c <file>.sha256` w macOS.

Programy nie są podpisane, więc Windows i macOS mówią, że nie wiedzą, kto je
zrobił.

### Linux {#linux}

| Pakiet | Instalacja | Usuwanie |
|---|---|---|
| `.deb` (Debian, Ubuntu) | `sudo apt install ./fauste-audio-inspector-<version>-x86_64.deb` | `sudo apt remove fauste-audio-inspector` |
| `.rpm` (Fedora) | `sudo dnf install ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo dnf remove fauste-audio-inspector` |
| `.rpm` (openSUSE) | `sudo zypper install --allow-unsigned-rpm ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo zypper remove fauste-audio-inspector` |
| AppImage (dowolna dystrybucja) | `chmod +x fauste-audio-inspector-<version>-x86_64.AppImage`, a potem uruchom go | usuń plik |
| Archiwum (`.tar.gz`) | rozpakuj je i uruchom `fauste-audio-inspector` | usuń folder |

Aby zaktualizować, zainstaluj nowszy pakiet w ten sam sposób.

- Dla komputerów ARM wybierz pliki z `aarch64`.
- Potrzebują systemu z 2022 roku lub nowszego (glibc 2.35 lub nowsza).
- Przez dowiązanie o nazwie `fauste-inspect` AppImage działa jako polecenie.

### Windows {#windows}

Otwórz `.msi`. Instaluje się tylko dla ciebie i nie wymaga administratora. Twoje
pliki audio i foldery mają potem program w swoim menu: w plikach pod **Otwórz za
pomocą**, a także w menu folderów (w Windows 11 pod **Pokaż więcej opcji**).

- **Niebieskie okno mówi, że system Windows ochronił ten komputer:** wybierz
  **Więcej informacji**, a potem **Uruchom mimo to**.
- **Windows 11 blokuje program i nie proponuje uruchomienia mimo to:** włączona
  jest **Inteligentna kontrola aplikacji**. Nie dopuszcza wyjątków i nie należy
  jej wyłączać dla jednego programu: najpierw sprawdź, przed czym cię chroni
  (**Zabezpieczenia Windows › Kontrola aplikacji i przeglądarki**).
- **Aktualizacja:** otwórz nowszy `.msi`. **Usuwanie:** użyj listy
  zainstalowanych programów.

Archiwum `.zip` to wersja przenośna: rozpakuj je i uruchom
`fauste-audio-inspector.exe`.

### macOS {#macos}

Otwórz `.dmg` i przeciągnij program do folderu **Aplikacje**. Za pierwszym razem
macOS odmawia jego otwarcia:

1. Wybierz **Gotowe**, a nie przeniesienie do Kosza.
2. Przejdź do **Ustawienia systemowe › Prywatność i ochrona**.
3. Obok nazwy wybierz **Otwórz mimo to** i podaj hasło.

Polecenie jest wewnątrz programu: `/Applications/Fauste Audio
Inspector.app/Contents/MacOS/fauste-inspect`. Aby go usunąć, przenieś program do
Kosza.

## Pierwsza analiza {#the-first-analysis}

1. Otwórz **Fauste Audio Inspector**.
2. Upuść kilka plików lub cały folder na okno albo użyj **Dodaj pliki** i
   **Dodaj folder**. Analiza zaczyna się od razu.
3. Wybierz utwór z listy, aby zobaczyć jego wynik, uzasadnienie i spektrogram.

![Lista utworów, każdy ze swoim wynikiem](../../images/guide/list.png)

Dalej: [okno](window.md) i [co oznacza każdy wynik](results.md).

## Formaty {#formats}

FLAC, ALAC, WAV, AIFF, CAF, WavPack, Monkey's Audio i DSD (DSF i DSDIFF).
Odczytywane są też MP3, AAC (M4A), Ogg Vorbis i Opus, aby powiedzieć, czym są.

Nieobsługiwane są: WavPack w trybie hybrydowym lub z więcej niż dwoma kanałami,
Opus z więcej niż dwoma kanałami, Monkey's Audio z próbkami zmiennoprzecinkowymi
oraz DSD skompresowane przez DST.
