# Qué significa cada resultado

| Resultado | Qué significa |
|---|---|
| **Sin indicios** | Las comprobaciones no encontraron nada raro. No es un certificado: mira [más abajo](#what-it-cannot-tell). |
| **Sospechoso** | Algo poco habitual, que también tiene explicaciones inocentes. |
| **Origen con pérdida casi seguro** | Es muy probable que el audio pasara por un MP3, un AAC o un Ogg Vorbis. Coinciden dos tipos de indicios. |
| **Dañado** | Falta parte del audio, o no es el que se codificó. |
| **No evaluado** | No se pudo comprobar. Se da la razón. |

Nunca dice qué probabilidad hay de que un archivo no sea auténtico. Eso depende
de cuántos archivos así haya en tu colección, y ningún programa puede saberlo.
Muestra lo que midió y cómo se comportó el mismo resultado con grabaciones de
origen conocido.

## Integridad {#integrity}

La **integridad** dice si el archivo está entero: **Íntegro**, **Dañado** o **No
se puede verificar**. Solo FLAC, WavPack y Monkey's Audio guardan lo necesario
para afirmar que están íntegros. Estar íntegro no dice nada de dónde viene el
audio.

![Una pista dañada: qué falta y dónde](../../images/guide/damaged.png)

## Qué mira {#what-it-looks-at}

- **Corte.** Los formatos con pérdida suelen descartar los sonidos más agudos.
  Si se acaban de golpe, siempre en la misma frecuencia, se anota. Algunas
  grabaciones se filtran así a propósito, de modo que por sí solo es únicamente
  sospechoso.
- **Huella del códec.** Los formatos con pérdida cortan el sonido en bloques
  cortos y redondean cada uno. Eso deja huellas, incluso en un FLAC hecho a
  partir de ellos.
- **Frecuencias altas que se apagan y se encienden**, bloque a bloque.
- **Sobremuestreo.** Un archivo a 96 kHz cuyo sonido se acaba donde lo hace el
  de un CD puede haberse subido. De momento nunca pasa de sospechoso.
- **DSD hecho a partir de un CD.** Un archivo DSD (de un SACD) cuyo sonido se
  acaba donde lo hace el de un CD se hizo probablemente con audio como el de un
  CD. Muchas discográficas lo hicieron, así que solo es sospechoso. Todo DSD
  tiene ruido propio por encima de lo que se oye.
- **Bits efectivos.** Un archivo de 24 bits cuyos últimos 8 bits son siempre
  cero contiene 16.

## Qué no puede decir {#what-it-cannot-tell}

![Una pista sin indicios](../../images/guide/no-indications.png)

**Sin indicios** significa que no se encontró nada, no que no hubiera nada que
encontrar.

- **Los archivos con pérdida de alta calidad, o cuya frecuencia de muestreo se
  cambió después**, pueden pasar inadvertidos. También los de Opus, salvo por su
  corte.
- **El sobremuestreo de 44,1 a 48 kHz, o hecho con un filtro suave.** En las
  pruebas no se detectó ninguno.
- **Quién lo hizo.** Una discográfica puede publicar una edición auténtica hecha
  con un máster con pérdida. Por eso nunca dice que un archivo sea falso.

Se probó con grabaciones de un solo artista: consulta la
[calibración](https://github.com/sanchezfauste/fauste-audio-inspector/blob/master/docs/technical/calibration.md).

## Qué hacer con un archivo sospechoso {#what-to-do-with-a-suspicious-file}

- Compáralo con otra edición, o con una copia del disco.
- Si lo compraste, pregunta a la tienda de dónde viene su máster.
- Si lo sospechoso es solo su frecuencia de muestreo o sus bits, el archivo no
  es peor que uno con la frecuencia más baja o con menos bits: simplemente ocupa
  más.
- Si está dañado, vuelve a descargarlo o a copiarlo, y conserva el viejo hasta
  que hayas comprobado el nuevo.

Un resultado es un indicio, no una prueba. No te bases solo en él para acusar a
una persona o a un vendedor, ni para borrar un archivo.
