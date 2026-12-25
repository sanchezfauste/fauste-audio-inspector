# Albumy i dzienniki kopiowania

Kopie płyt CD często mają dziennik (`.log`, `.accurip`) lub listę sum
kontrolnych (`.md5`, `.ffp`, `.sfv`). Dodaj cały folder, a zostaną porównane z
dźwiękiem, na twoim własnym komputerze. Wynik jest pod nazwą folderu, a
wyjaśnienie w sekcji **Jego album**.

![Co program mówi o albumie](../../images/guide/album.png)

| Wynik | Co oznacza |
|---|---|
| **Zgadza się z zapisem** | Dźwięk jest dokładnie taki jak w kopii. |
| **Częściowo się zgadza** | To, co dało się porównać, jest takie samo, ale są utwory tylko po jednej stronie albo niektórych nie dało się odczytać. |
| **Różni się od zapisu** | Niektóre utwory lub wszystkie takie nie są. Powoduje to uszkodzony plik, a także dziennik z innej kopii, zmiana głośności, przycięta cisza lub inne tłoczenie. |
| **Pliki zmienione od tamtej pory** | Pliki nie są te same; wystarczy do tego edycja ich tagów. |
| **Nie ma czego porównać** | Na przykład dziennik płyty CD obok plików 96 kHz albo obok płyty zapisanej w jednym pliku. |

Zgodność mówi, że kopia jest dokładna, a nie, że płyta miała dobry master.
Dziennik można napisać ręcznie, a jego podpis nie jest sprawdzany.

Program wymienia też utwory, których dźwięk nagle urywa się na końcu, chyba że
następny go kontynuuje, oraz te, które nie są jak pozostałe: inny format, inna
częstotliwość próbkowania lub liczba bitów albo inny wynik w sprawie stratnego
pochodzenia.
