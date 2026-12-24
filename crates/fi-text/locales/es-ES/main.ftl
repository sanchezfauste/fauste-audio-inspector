# Fauste Audio Inspector, español.

decimal-separator = ,

## The one result of a track

headline-damaged = Dañado
headline-lossy = Origen con pérdida casi seguro
headline-upsampled = Sobremuestreo casi seguro
headline-suspicious = Sospechoso
headline-not-assessed = No evaluado
headline-no-indications = Sin indicios

integrity-intact = Íntegro
integrity-damaged = Dañado
integrity-cannot-be-verified = No se puede verificar

## What was found, in a sentence

summary-damaged = El archivo está dañado: falta parte del audio o no es lo que se codificó.
summary-lossy-almost-certain = Es muy probable que este audio se hiciera a partir de un archivo con pérdida ({ $codec }).
summary-lossy-suspicious = Algo en este audio es típico de los archivos con pérdida, pero también tiene explicaciones inocentes.
summary-upsampled-almost-certain = Es muy probable que este audio se hiciera a { $source } kHz y se subiera después a { $rate } kHz.
summary-upsampled-suspicious = Puede que este audio se hiciera a { $source } kHz y se subiera después a { $rate } kHz.
summary-padded = Solo { $used } de sus { $stated } bits llevan información.
summary-no-indications = Las comprobaciones no han encontrado nada raro. Eso no demuestra de dónde viene el audio.
summary-not-assessed-lossy = No se ha podido comprobar si tiene un origen con pérdida: { $reason }
summary-not-assessed-upsampled = No se ha podido comprobar el sobremuestreo: { $reason }

reason-lossy-format = el archivo usa un formato con pérdida, así que su audio es con pérdida por definición.
reason-unknown-format = no se sabe si este formato es sin pérdida.
reason-too-short = la pista es demasiado corta.
reason-too-quiet = la pista está en silencio o casi.
reason-no-high-sound = tiene muy poco sonido en las frecuencias altas que se examinan.
reason-repeating = su sonido se repite con tanta exactitud que la casualidad parecería una prueba.
reason-too-damaged = hay muy poco audio seguido sin daños.
reason-rate-not-covered = la comprobación no cubre esta frecuencia de muestreo.
reason-rate-too-low = no es habitual subir audio de una frecuencia menor a esta.

## Evidence

evidence-cutoff = El sonido se corta de golpe en { $khz } kHz.
evidence-framing = Hay huellas de la codificación { $codec }, siempre con la misma alineación.
evidence-holes = Las frecuencias altas, desde { $khz } kHz, se apagan y se encienden por bloques.
evidence-wall-empty = El sonido se corta donde acaba el de una grabación a { $source } kHz, y por encima no hay nada.
evidence-wall = El sonido se corta donde acaba el de una grabación a { $source } kHz, aunque por encima queda algo.
evidence-padded = Los { $unused } bits más bajos de todas las muestras son cero.
evidence-gap = Falta audio entre { $from } y { $to }.
evidence-corrupt = Hay datos dañados en { $at }.
evidence-truncated = El archivo acaba antes de tiempo: están { $decoded } de { $expected }.
evidence-incomplete = El archivo debería durar { $expected }, pero solo se han podido leer { $decoded }.
evidence-non-finite = { $count ->
    [one] Una muestra no es un número válido, en { $at }.
   *[other] { $count } muestras no son números válidos, la primera en { $at }.
}
evidence-checksum = El audio no es el que se codificó: su suma de verificación no coincide.
evidence-more-faults = { $count ->
    [one] Hay un fallo más.
   *[other] Hay { $count } fallos más.
}

share-throughout = Aparece en { $parts } de las { $of } partes analizadas ({ $percent } %), en toda la pista.
share-between = Aparece en { $parts } de las { $of } partes analizadas ({ $percent } %), entre { $from } y { $to }.

## What else could explain it

alternative-cutoff = La grabación se filtró al masterizarla, o viene de una fuente antigua o de radio.
alternative-framing = La propia discográfica la publicó a partir de un máster con pérdida, o usó un fragmento con pérdida en la mezcla.
alternative-holes = Se usó una puerta de ruido o una reducción de ruido fuerte, o la música es sintética y muy escasa.
alternative-wall = Se grabó o se masterizó a la frecuencia menor, o no tiene sonido en frecuencias tan altas.
alternative-padded = Un máster de 16 bits se entregó en un archivo mayor. El sonido es el mismo.
alternative-damaged = La descarga o la copia se interrumpió, o el disco tiene errores.

## What you can do

advice-compare = Compáralo con otra edición o con una copia extraída del disco.
advice-ask = Si lo has comprado, pregunta a la tienda de dónde viene su máster.
advice-original-rate = No hace falta sustituirlo: contiene lo mismo que un archivo a la frecuencia menor, pero ocupa más.
advice-again = Descarga o copia el archivo otra vez, y conserva este hasta comprobar el nuevo.
advice-nothing = No hace falta hacer nada.
advice-other-check = Su origen se puede comprobar de otras maneras, por ejemplo comparándolo con otra edición.

## What the result cannot rule out

limit-high-bitrate-lossy = Los archivos con pérdida de alta calidad pueden dejar muy pocas huellas.
limit-resampled-lossy = Un cambio de frecuencia de muestreo borra casi todas las huellas de un archivo con pérdida.
limit-not-covered-codecs = No hay una comprobación específica para algunos códecs, como Opus.
limit-framing-not-covered = Por encima de 48 kHz no se buscan huellas de códecs, solo cortes de frecuencia.
limit-hidden-padding = Un cambio de volumen o el ruido añadido pueden ocultar que un archivo tenía menos bits.
limit-gentle-upsampling = No se detecta el sobremuestreo con un filtro suave, ni el de una fuente sin frecuencias altas.
limit-coverage = Se han podido examinar { $parts } de las { $of } partes de la pista.
limit-intact = Íntegro solo significa que el archivo contiene lo que se codificó, venga de donde venga.

## How reliable the result is

calibration-lossy = { $count ->
    [0] En las pruebas con { $tracks } pistas auténticas de { $albums } discos, ninguna dio este resultado.
   *[other] En las pruebas con { $tracks } pistas auténticas de { $albums } discos, { $count } dieron este resultado.
}
calibration-one-style = Todas eran de un solo estilo musical. Los demás no se han probado y podrían comportarse de otra manera.
calibration-upsampled = La comprobación del sobremuestreo no se ha probado con grabaciones auténticas de alta resolución.

## Files that could not be analysed

error-io = No se ha podido leer el archivo: { $error }
error-unsupported = El formato no es compatible.
error-stereo-flac-32 = El FLAC estéreo de 32 bits todavía no es compatible.
error-no-audio = El archivo no tiene audio.
error-malformed = El archivo está mal formado: { $error }
error-crashed = No se ha podido analizar el archivo por un error de la aplicación.

## Headings of the explanation

heading-why = ¿Por qué?
heading-alternatives = ¿Qué más podría explicarlo?
heading-advice = ¿Qué puedo hacer?
heading-limits = Lo que esto no puede descartar
heading-calibration = ¿Cuánto me puedo fiar?

## Command line

cli-about = Examina archivos de audio y explica lo que muestra su sonido. Los archivos solo se leen, y nada sale de este ordenador.
cli-paths = Archivos, o carpetas con todo su contenido
cli-why = Explica cada resultado por completo
cli-lang = Idioma de los resultados: { $languages }
cli-jobs = Archivos que se analizan a la vez
cli-help = Muestra esta ayuda
cli-version = Muestra la versión
cli-exit-codes = Código de salida: 0 si no se ha encontrado nada, 1 si algún archivo es sospechoso o está dañado, 2 si alguno no se ha podido analizar.
cli-no-audio = Aquí no hay archivos de audio.
cli-not-analysed = No analizado
