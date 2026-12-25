# Co oznacza każdy wynik

| Wynik | Co oznacza |
|---|---|
| **Brak oznak** | Badania nie znalazły nic nietypowego. To nie jest certyfikat: zobacz [niżej](#what-it-cannot-tell). |
| **Podejrzany** | Coś nietypowego, co ma też niewinne wyjaśnienia. |
| **Stratne pochodzenie prawie pewne** | Dźwięk najprawdopodobniej przeszedł przez MP3, AAC lub Ogg Vorbis. Zgadzają się dwa rodzaje oznak. |
| **Uszkodzony** | Części dźwięku brakuje albo nie jest tym, co zakodowano. |
| **Nie oceniono** | Nie dało się sprawdzić. Podana jest przyczyna. |

Program nigdy nie mówi, jak prawdopodobne jest, że plik nie jest autentyczny. To
zależy od tego, jak częste są takie pliki w twojej kolekcji, a tego żaden
program nie może wiedzieć. Pokazuje, co zmierzył i jak ten sam wynik wypadał na
nagraniach o znanym pochodzeniu.

## Integralność {#integrity}

**Integralność** mówi, czy plik jest cały: **Nienaruszony**, **Uszkodzony** lub
**Nie można sprawdzić**. Tylko FLAC, WavPack i Monkey's Audio zawierają to, co
potrzebne, by uznać je za nienaruszone. Nie mówi to nic o tym, skąd pochodzi
dźwięk.

![Uszkodzony utwór: czego brakuje i gdzie](../../images/guide/damaged.png)

## Co jest badane {#what-it-looks-at}

- **Odcięcie.** Formaty stratne zwykle wyrzucają najwyższe dźwięki. Jeśli
  urywają się nagle, zawsze przy tej samej częstotliwości, jest to odnotowane.
  Niektóre nagrania filtruje się tak celowo, więc samo w sobie jest to tylko
  podejrzane.
- **Wyrównanie kodeka.** Formaty stratne tną dźwięk na krótkie bloki i
  zaokrąglają każdy z nich. To zostawia ślady, nawet w pliku FLAC zrobionym z
  nich.
- **Wysokie częstotliwości, które gasną i wracają**, blok po bloku.
- **Nadpróbkowanie.** Plik 96 kHz, którego dźwięk kończy się tam, gdzie dźwięk
  płyty CD, mógł zostać podniesiony. Na razie to nigdy nie jest więcej niż
  podejrzane.
- **DSD zrobione z CD.** Plik DSD (z SACD), którego dźwięk kończy się tam, gdzie
  dźwięk płyty CD, zrobiono prawdopodobnie z dźwięku takiego jak na CD. Wiele
  wytwórni tak robiło, więc jest to tylko podejrzane. Każde DSD ma własny szum
  powyżej tego, co słychać.
- **Efektywne bity.** Plik 24-bitowy, którego ostatnie 8 bitów to zawsze zera,
  zawiera ich 16.

## Czego nie da się stwierdzić {#what-it-cannot-tell}

![Utwór bez oznak](../../images/guide/no-indications.png)

**Brak oznak** oznacza, że nic nie znaleziono, a nie, że nie było czego szukać.

- **Pliki stratne wysokiej jakości lub takie, których częstotliwość próbkowania
  później zmieniono**, mogą pozostać niezauważone. Także Opus, poza jego
  odcięciem.
- **Nadpróbkowanie z 44,1 do 48 kHz albo zrobione łagodnym filtrem.** W testach
  nie wykryto żadnego.
- **Kto to zrobił.** Wytwórnia może wydać autentyczne wydanie zrobione ze
  stratnego mastera. Dlatego program nigdy nie mówi, że plik jest fałszywy.

Testowano go na nagraniach tylko jednego artysty: zobacz
[kalibrację](https://github.com/sanchezfauste/fauste-audio-inspector/blob/master/docs/technical/calibration.md).

## Co zrobić z podejrzanym plikiem {#what-to-do-with-a-suspicious-file}

- Porównaj go z innym wydaniem albo z kopią płyty.
- Jeśli został kupiony, zapytaj sklep, skąd pochodzi jego master.
- Jeśli podejrzana jest tylko częstotliwość próbkowania lub liczba bitów, plik
  nie jest gorszy od takiego z niższą częstotliwością lub z mniejszą liczbą
  bitów: zajmuje tylko więcej miejsca.
- Jeśli jest uszkodzony, pobierz go lub skopiuj ponownie i zachowaj stary,
  dopóki nie sprawdzisz nowego.

Wynik to poszlaka, a nie dowód. Nie opieraj się tylko na nim, by oskarżyć osobę
lub sprzedawcę ani by usunąć plik.
