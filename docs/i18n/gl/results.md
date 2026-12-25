# Que significa cada resultado

| Resultado | Que significa |
|---|---|
| **Sen indicios** | As comprobacións non atoparon nada raro. Non é un certificado: mira [máis abaixo](#what-it-cannot-tell). |
| **Sospeitoso** | Algo pouco habitual, que tamén ten explicacións inocentes. |
| **Orixe con perda case seguro** | É moi probable que o audio pasase por un MP3, un AAC ou un Ogg Vorbis. Coinciden dous tipos de indicios. |
| **Danado** | Falta parte do audio, ou non é o que se codificou. |
| **Non avaliado** | Non se puido comprobar. Dáse a razón. |

Nunca di que probabilidade hai de que un ficheiro non sexa auténtico. Iso
depende de cantos ficheiros así haxa na túa colección, e ningún programa pode
sabelo. Mostra o que mediu e como se comportou o mesmo resultado con gravacións
de orixe coñecida.

## Integridade {#integrity}

A **integridade** di se o ficheiro está enteiro: **Íntegro**, **Danado** ou
**Non se pode verificar**. Só FLAC, WavPack e Monkey's Audio gardan o necesario
para afirmar que están íntegros. Estar íntegro non di nada de onde vén o audio.

![Unha pista danada: que falta e onde](../../images/guide/damaged.png)

## Que mira {#what-it-looks-at}

- **Corte.** Os formatos con perda adoitan descartar os sons máis agudos. Se se
  acaban de golpe, sempre na mesma frecuencia, anótase. Algunhas gravacións
  fíltranse así a propósito, de modo que por si só é unicamente sospeitoso.
- **Aliñamento do códec.** Os formatos con perda cortan o son en bloques curtos
  e redondean cada un. Iso deixa rastros, mesmo nun FLAC feito a partir deles.
- **Frecuencias altas que se apagan e se acenden**, bloque a bloque.
- **Sobremostraxe.** Un ficheiro a 96 kHz cuxo son se acaba onde o fai o dun CD
  puido subirse. De momento nunca pasa de sospeitoso.
- **DSD feito a partir dun CD.** Un ficheiro DSD (dun SACD) cuxo son se acaba
  onde o fai o dun CD fíxose probablemente con audio como o dun CD. Moitas
  discográficas fixérono, así que só é sospeitoso. Todo DSD ten ruído propio por
  enriba do que se oe.
- **Bits efectivos.** Un ficheiro de 24 bits cuxos últimos 8 bits son sempre
  cero contén 16.

## Que non pode dicir {#what-it-cannot-tell}

![Unha pista sen indicios](../../images/guide/no-indications.png)

**Sen indicios** significa que non se atopou nada, non que non houbese nada que
atopar.

- **Os ficheiros con perda de alta calidade, ou cuxa frecuencia de mostraxe se
  cambiou despois**, poden pasar inadvertidos. Tamén os de Opus, salvo polo seu
  corte.
- **A sobremostraxe de 44,1 a 48 kHz, ou feita cun filtro suave.** Nas probas
  non se detectou ningunha.
- **Quen o fixo.** Unha discográfica pode publicar unha edición auténtica feita
  cun máster con perda. Por iso nunca di que un ficheiro sexa falso.

Probouse con gravacións dun só artista: consulta a
[calibración](https://github.com/sanchezfauste/fauste-audio-inspector/blob/master/docs/technical/calibration.md).

## Que facer cun ficheiro sospeitoso {#what-to-do-with-a-suspicious-file}

- Compárao con outra edición, ou cunha copia do disco.
- Se o mercaches, pregunta na tenda de onde vén o seu máster.
- Se o sospeitoso é só a súa frecuencia de mostraxe ou os seus bits, o ficheiro
  non é peor ca un coa frecuencia máis baixa ou con menos bits: simplemente
  ocupa máis.
- Se está danado, volve descargalo ou copialo, e conserva o vello ata que
  comprobes o novo.

Un resultado é un indicio, non unha proba. Non te bases só nel para acusar a
unha persoa ou a un vendedor, nin para borrar un ficheiro.
