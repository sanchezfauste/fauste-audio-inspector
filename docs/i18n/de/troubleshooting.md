# Fehlerbehebung

## Windows oder macOS weigern sich, es zu öffnen {#windows-or-macos-refuse-to-open-it}

Die Programme sind nicht signiert. Was zu wählen ist, steht unter [Erste
Schritte](getting-started.md#windows).

## Das Fenster öffnet sich nicht {#the-window-does-not-open}

Es braucht einen Grafiktreiber mit OpenGL 2 oder neuer. Manche virtuellen
Maschinen und Remotedesktops haben keinen: Nutze dort [den
Befehl](command-line.md).

## Dateien abzulegen bewirkt nichts {#dropping-files-does-nothing}

Das kommt auf Linux-Desktops mit Wayland und ohne XWayland vor. Nutze **Dateien
hinzufügen** und **Ordner hinzufügen**.

## Eine Datei wird nicht bewertet {#a-file-is-not-assessed}

Der Grund steht in ihrer Erklärung. Meist ist sie still, zu kurz oder in einem
verlustbehafteten Format, bei dem es keine verlustbehaftete Herkunft zu suchen
gibt. Ließ sie sich nicht öffnen, sieh nach, welche
[Formate](getting-started.md#formats) nicht unterstützt werden.

## Eine echte Aufnahme ist verdächtig {#a-genuine-recording-is-suspicious}

Das kann vorkommen: Manche sind mit Absicht steil gefiltert. Lies **Was könnte
es noch erklären?** und vergleiche sie mit einer anderen Ausgabe. Es ist auch
die nützlichste Meldung überhaupt: [Sag
uns](https://github.com/sanchezfauste/fauste-audio-inspector/issues), was das
Programm gezeigt hat und woher du weißt, woher die Datei kommt. Hänge keinen
urheberrechtlich geschützten Ton an.

## Eine Datei hat sich geändert, ihr Ergebnis aber nicht {#a-file-has-changed-but-its-result-has-not}

Ein Ergebnis wird aufbewahrt, solange Größe und Datum der Datei gleich sind.
Wähle **Erneut analysieren**.

## Beim Vergleichen nach Gehör kommt kein Ton {#comparing-by-ear-has-no-sound}

Der Ton kommt aus dem Gerät, das dein System verwendet. Wähle in den
Toneinstellungen des Systems ein anderes und bereite die Passage noch einmal
vor.

## Manche Namen erscheinen als Kästchen {#some-names-are-shown-as-boxes}

Keine Schrift deines Systems hat diese Buchstaben. Installiere eine, die sie
hat, und öffne das Programm erneut. Sonst ist nichts betroffen.

## Ein Problem melden {#reporting-a-problem}

Die Logs liegen im Ordner `logs`: siehe [Daten und
Datenschutz](data-and-privacy.md#where). Sie können Pfade deiner Dateien
enthalten, also sieh sie dir an, bevor du sie weitergibst.
