# Rozwiązywanie problemów

## Windows lub macOS odmawia otwarcia {#windows-or-macos-refuse-to-open-it}

Programy nie są podpisane. [Pierwsze kroki](getting-started.md#windows) mówią,
co wybrać.

## Okno się nie otwiera {#the-window-does-not-open}

Potrzebny jest sterownik graficzny z OpenGL 2 lub nowszym. Niektóre maszyny
wirtualne i pulpity zdalne go nie mają: użyj tam [polecenia](command-line.md).

## Upuszczanie plików nic nie daje {#dropping-files-does-nothing}

Zdarza się to na pulpitach Linuksa z Wayland i bez XWayland. Użyj **Dodaj
pliki** i **Dodaj folder**.

## Plik nie został oceniony {#a-file-is-not-assessed}

Przyczyna jest w jego wyjaśnieniu. Zwykle jest cichy, za krótki albo w formacie
stratnym, w którym nie ma stratnego pochodzenia do szukania. Jeśli nie dało się
go otworzyć, sprawdź, które [formaty](getting-started.md#formats) nie są
obsługiwane.

## Autentyczne nagranie jest podejrzane {#a-genuine-recording-is-suspicious}

To się zdarza: niektóre są celowo stromo filtrowane. Przeczytaj **Co jeszcze
mogłoby to wyjaśnić?** i porównaj je z innym wydaniem. To także najbardziej
przydatne zgłoszenie, jakie istnieje: [napisz
nam](https://github.com/sanchezfauste/fauste-audio-inspector/issues), co pokazał
program i skąd wiesz, skąd pochodzi plik. Nie załączaj dźwięku chronionego
prawem autorskim.

## Plik się zmienił, ale jego wynik nie {#a-file-has-changed-but-its-result-has-not}

Wynik jest przechowywany, dopóki rozmiar i data pliku są takie same. Wybierz
**Przeanalizuj ponownie**.

## Przy porównaniu na słuch nie ma dźwięku {#comparing-by-ear-has-no-sound}

Dźwięk wychodzi z urządzenia, którego używa twój system. Wybierz inne w
ustawieniach dźwięku systemu i przygotuj fragment ponownie.

## Niektóre nazwy wyglądają jak kwadraciki {#some-names-are-shown-as-boxes}

Żadna czcionka w twoim systemie nie ma tych liter. Zainstaluj taką, która je ma,
i otwórz program ponownie. Nie wpływa to na nic innego.

## Zgłaszanie problemu {#reporting-a-problem}

Logi są w folderze `logs`: zobacz [Dane i
prywatność](data-and-privacy.md#where). Mogą zawierać ścieżki twoich plików,
więc przejrzyj je, zanim je udostępnisz.
