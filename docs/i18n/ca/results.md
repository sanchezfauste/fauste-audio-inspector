# Què vol dir cada resultat

| Resultat | Què vol dir |
|---|---|
| **Sense indicis** | Les comprovacions no van trobar res d'estrany. No és un certificat: mira [més avall](#what-it-cannot-tell). |
| **Sospitós** | Una cosa poc habitual, que també té explicacions innocents. |
| **Origen amb pèrdua gairebé segur** | És molt probable que l'àudio passés per un MP3, un AAC o un Ogg Vorbis. Coincideixen dos tipus d'indicis. |
| **Danyat** | Falta part de l'àudio, o no és el que es va codificar. |
| **No avaluat** | No es va poder comprovar. Se'n dona la raó. |

Mai no diu quina probabilitat hi ha que un fitxer no sigui autèntic. Això depèn
de quants fitxers així hi hagi a la teva col·lecció, i cap programa no ho pot
saber. Mostra el que va mesurar i com es va comportar el mateix resultat amb
gravacions d'origen conegut.

## Integritat {#integrity}

La **integritat** diu si el fitxer és sencer: **Íntegre**, **Danyat** o **No es
pot verificar**. Només FLAC, WavPack i Monkey's Audio guarden el que cal per
afirmar que estan íntegres. Estar íntegre no diu res d'on ve l'àudio.

![Una pista danyada: què falta i on](../../images/guide/damaged.png)

## Què mira {#what-it-looks-at}

- **Tall.** Els formats amb pèrdua solen descartar els sons més aguts. Si
  s'acaben de cop, sempre a la mateixa freqüència, s'anota. Algunes gravacions
  es filtren així expressament, de manera que per si sol només és sospitós.
- **Alineació del còdec.** Els formats amb pèrdua tallen el so en blocs curts i
  arrodoneixen cadascun. Això deixa rastres, fins i tot en un FLAC fet a partir
  d'ells.
- **Freqüències altes que s'apaguen i s'encenen**, bloc a bloc.
- **Sobremostreig.** Un fitxer a 96 kHz amb un so que s'acaba on ho fa el d'un
  CD pot haver estat apujat. De moment mai no passa de sospitós.
- **DSD fet a partir d'un CD.** Un fitxer DSD (d'un SACD) amb un so que s'acaba
  on ho fa el d'un CD es va fer probablement amb àudio com el d'un CD. Moltes
  discogràfiques ho van fer, així que només és sospitós. Tot DSD té soroll propi
  per damunt del que se sent.
- **Bits efectius.** Un fitxer de 24 bits amb els últims 8 bits sempre a zero en
  conté 16.

## Què no pot dir {#what-it-cannot-tell}

![Una pista sense indicis](../../images/guide/no-indications.png)

**Sense indicis** vol dir que no es va trobar res, no que no hi hagués res per
trobar.

- **Els fitxers amb pèrdua d'alta qualitat, o amb la freqüència de mostratge
  canviada després**, poden passar desapercebuts. També els d'Opus, llevat del
  seu tall.
- **El sobremostreig de 44,1 a 48 kHz, o fet amb un filtre suau.** A les proves
  no se'n va detectar cap.
- **Qui ho va fer.** Una discogràfica pot publicar una edició autèntica feta amb
  un màster amb pèrdua. Per això mai no diu que un fitxer sigui fals.

Es va provar amb gravacions d'un sol artista: consulta el
[calibratge](https://github.com/sanchezfauste/fauste-audio-inspector/blob/master/docs/technical/calibration.md).

## Què fer amb un fitxer sospitós {#what-to-do-with-a-suspicious-file}

- Compara'l amb una altra edició, o amb una còpia del disc.
- Si el vas comprar, pregunta a la botiga d'on ve el seu màster.
- Si el que és sospitós és només la freqüència de mostratge o els bits, el
  fitxer no és pitjor que un amb la freqüència més baixa o amb menys bits:
  simplement ocupa més.
- Si està danyat, torna'l a baixar o a copiar, i conserva el vell fins que hagis
  comprovat el nou.

Un resultat és un indici, no una prova. No et basis només en ell per acusar una
persona o un venedor, ni per esborrar un fitxer.
