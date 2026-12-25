# Was jedes Ergebnis bedeutet

| Ergebnis | Was es bedeutet |
|---|---|
| **Keine Anzeichen** | Die Prüfungen haben nichts Ungewöhnliches gefunden. Das ist kein Zertifikat: siehe [unten](#what-it-cannot-tell). |
| **Verdächtig** | Etwas Ungewöhnliches, das auch harmlose Erklärungen hat. |
| **Verlustbehaftete Herkunft fast sicher** | Der Ton ging sehr wahrscheinlich durch eine MP3, ein AAC oder ein Ogg Vorbis. Zwei Arten von Anzeichen stimmen überein. |
| **Beschädigt** | Ein Teil des Tons fehlt oder ist nicht das, was codiert wurde. |
| **Nicht bewertet** | Es ließ sich nicht prüfen. Der Grund wird genannt. |

Es sagt nie, wie wahrscheinlich es ist, dass eine Datei nicht echt ist. Das
hängt davon ab, wie häufig solche Dateien in deiner Sammlung sind, und das kann
kein Programm wissen. Es zeigt, was es gemessen hat und wie sich dasselbe
Ergebnis bei Aufnahmen bekannter Herkunft verhielt.

## Unversehrtheit {#integrity}

Die **Unversehrtheit** sagt, ob die Datei vollständig ist: **Unversehrt**,
**Beschädigt** oder **Nicht überprüfbar**. Nur FLAC, WavPack und Monkey's Audio
enthalten, was nötig ist, um sie unversehrt zu nennen. Das sagt nichts darüber,
woher der Ton kommt.

![Ein beschädigter Titel: was fehlt und wo](../../images/guide/damaged.png)

## Was untersucht wird {#what-it-looks-at}

- **Grenzfrequenz.** Verlustbehaftete Formate werfen meist die höchsten Töne
  weg. Enden diese abrupt, immer bei derselben Frequenz, wird das vermerkt.
  Manche Aufnahmen sind mit Absicht so gefiltert, daher ist es allein nur
  verdächtig.
- **Ausrichtung des Codecs.** Verlustbehaftete Formate zerlegen den Ton in kurze
  Blöcke und runden jeden davon. Das hinterlässt Spuren, auch in einem daraus
  erstellten FLAC.
- **Hohe Frequenzen, die aus- und angehen**, Block für Block.
- **Upsampling.** Eine Datei mit 96 kHz, deren Ton dort endet, wo der einer CD
  endet, kann hochgerechnet sein. Vorerst ist das nie mehr als verdächtig.
- **DSD aus einer CD.** Eine DSD-Datei (von einer SACD), deren Ton dort endet,
  wo der einer CD endet, wurde wahrscheinlich aus Ton wie dem einer CD erstellt.
  Viele Plattenfirmen taten das, daher ist es nur verdächtig. Jedes DSD hat
  eigenes Rauschen oberhalb des Hörbaren.
- **Tatsächliche Bits.** Eine Datei mit 24 Bit, deren letzte 8 Bit immer null
  sind, enthält 16.

## Was es nicht sagen kann {#what-it-cannot-tell}

![Ein Titel ohne Anzeichen](../../images/guide/no-indications.png)

**Keine Anzeichen** heißt, dass nichts gefunden wurde, nicht, dass es nichts zu
finden gab.

- **Verlustbehaftete Dateien hoher Qualität, oder solche, deren Abtastrate
  später geändert wurde**, können unbemerkt bleiben. Das gilt auch für Opus,
  abgesehen von seiner Grenzfrequenz.
- **Upsampling von 44,1 auf 48 kHz, oder mit einem sanften Filter.** In den
  Tests wurde nichts davon erkannt.
- **Wer es war.** Eine Plattenfirma kann eine echte Veröffentlichung aus einem
  verlustbehafteten Master machen. Deshalb sagt es nie, dass eine Datei falsch
  ist.

Getestet wurde es mit Aufnahmen eines einzigen Künstlers: siehe die
[Kalibrierung](https://github.com/sanchezfauste/fauste-audio-inspector/blob/master/docs/technical/calibration.md).

## Was tun mit einer verdächtigen Datei {#what-to-do-with-a-suspicious-file}

- Vergleiche sie mit einer anderen Ausgabe oder mit einer Kopie der Disc.
- Hast du sie gekauft, frage den Shop, woher sein Master kommt.
- Sind nur ihre Abtastrate oder ihre Bits verdächtig, ist die Datei nicht
  schlechter als eine mit der niedrigeren Rate oder mit weniger Bits: Sie
  braucht nur mehr Platz.
- Ist sie beschädigt, lade oder kopiere sie noch einmal, und behalte die alte,
  bis du die neue geprüft hast.

Ein Ergebnis ist ein Anzeichen, kein Beweis. Stütze dich nicht allein darauf, um
eine Person oder einen Händler zu beschuldigen oder eine Datei zu löschen.
