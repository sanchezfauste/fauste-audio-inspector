# Dépannage

## Windows ou macOS refusent de l'ouvrir {#windows-or-macos-refuse-to-open-it}

Les programmes ne sont pas signés. [Premiers pas](getting-started.md#windows)
dit quoi choisir.

## La fenêtre ne s'ouvre pas {#the-window-does-not-open}

Il faut un pilote graphique avec OpenGL 2 ou plus récent. Certaines machines
virtuelles et certains bureaux à distance n'en ont pas : utilisez alors [la
commande](command-line.md).

## Déposer des fichiers ne fait rien {#dropping-files-does-nothing}

Cela arrive sur les bureaux Linux avec Wayland et sans XWayland. Utilisez
**Ajouter des fichiers** et **Ajouter un dossier**.

## Un fichier n'est pas évalué {#a-file-is-not-assessed}

La raison est dans son explication. D'ordinaire, il est silencieux, trop court,
ou dans un format avec perte, où il n'y a pas d'origine avec perte à chercher.
S'il n'a pas pu être ouvert, voyez quels [formats](getting-started.md#formats)
ne sont pas pris en charge.

## Un enregistrement authentique est suspect {#a-genuine-recording-is-suspicious}

Cela peut arriver : certains sont filtrés brusquement exprès. Lisez **Qu’est-ce
qui pourrait aussi l’expliquer ?** et comparez-le avec une autre édition. C'est
aussi le signalement le plus utile qui soit :
[dites-nous](https://github.com/sanchezfauste/fauste-audio-inspector/issues) ce
que le programme a montré et comment vous savez d'où vient le fichier. Ne
joignez pas de son protégé par le droit d'auteur.

## Un fichier a changé, mais pas son résultat {#a-file-has-changed-but-its-result-has-not}

Un résultat est conservé tant que la taille et la date du fichier sont les
mêmes. Choisissez **Analyser à nouveau**.

## Comparer à l'oreille reste muet {#comparing-by-ear-has-no-sound}

Le son sort par le périphérique que votre système utilise. Choisissez-en un
autre dans les réglages de son du système, et préparez de nouveau le passage.

## Certains noms s'affichent comme des carrés {#some-names-are-shown-as-boxes}

Aucune police de votre système n'a ces lettres. Installez-en une qui les a et
rouvrez le programme. Rien d'autre n'est touché.

## Signaler un problème {#reporting-a-problem}

Les journaux sont dans le dossier `logs` : voir [Données et
confidentialité](data-and-privacy.md#where). Ils peuvent contenir des chemins de
vos fichiers : regardez-les avant de les partager.
