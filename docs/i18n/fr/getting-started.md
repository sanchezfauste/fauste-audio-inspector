# Premiers pas

## Installer {#install}

Téléchargez un paquet pour votre système depuis la page des
[versions](https://github.com/sanchezfauste/fauste-audio-inspector/releases) du
projet, dès qu'il y aura une version. D'ici là, vous pouvez [le compiler depuis
son code
source](https://github.com/sanchezfauste/fauste-audio-inspector#build-from-source).

Chaque paquet apporte la fenêtre, la commande `fauste-inspect` et les licences.
Aucun ne s'impose comme le programme qui ouvre votre musique. Chaque fichier est
accompagné d'un `.sha256`. Pour vérifier un téléchargement, exécutez `sha256sum
-c <file>.sha256` sous Linux ou `shasum -a 256 -c <file>.sha256` sous macOS.

Les programmes ne sont pas signés : Windows et macOS disent donc qu'ils ne
savent pas qui les a faits.

### Linux {#linux}

| Paquet | Installer | Supprimer |
|---|---|---|
| `.deb` (Debian, Ubuntu) | `sudo apt install ./fauste-audio-inspector-<version>-x86_64.deb` | `sudo apt remove fauste-audio-inspector` |
| `.rpm` (Fedora) | `sudo dnf install ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo dnf remove fauste-audio-inspector` |
| `.rpm` (openSUSE) | `sudo zypper install --allow-unsigned-rpm ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo zypper remove fauste-audio-inspector` |
| AppImage (toute distribution) | `chmod +x fauste-audio-inspector-<version>-x86_64.AppImage`, puis lancez-le | supprimez le fichier |
| Archive (`.tar.gz`) | extrayez-la et lancez `fauste-audio-inspector` | supprimez le dossier |

Pour mettre à jour, installez le nouveau paquet de la même façon.

- Pour les ordinateurs ARM, choisissez les fichiers avec `aarch64`.
- Ils demandent un système de 2022 ou plus récent (glibc 2.35 ou ultérieure).
- Par un lien nommé `fauste-inspect`, l'AppImage est la commande.

### Windows {#windows}

Ouvrez le `.msi`. Il s'installe pour vous seul et ne demande pas
d'administrateur. Vos fichiers audio et vos dossiers ont alors le programme dans
leur menu : sous **Ouvrir avec** pour les fichiers, et dans le menu des dossiers
(sous Windows 11, dans **Afficher d'autres options**).

- **Une fenêtre bleue dit que Windows a protégé votre ordinateur :** choisissez
  **Informations complémentaires**, puis **Exécuter quand même**.
- **Windows 11 le bloque et ne propose pas de l'exécuter quand même :** le
  **Contrôle intelligent des applications** est activé. Il n'admet pas
  d'exceptions, et vous ne devriez pas le désactiver pour un seul programme :
  voyez d'abord de quoi il vous protège (**Sécurité Windows › Contrôle des
  applications et du navigateur**).
- **Mettre à jour :** ouvrez le nouveau `.msi`. **Supprimer :** utilisez la
  liste des programmes installés.

L'archive `.zip` est une solution portable : extrayez-la et lancez
`fauste-audio-inspector.exe`.

### macOS {#macos}

Ouvrez le `.dmg` et faites glisser le programme vers **Applications**. La
première fois, macOS refuse de l'ouvrir :

1. Choisissez **Terminé**, et non le placement dans la corbeille.
2. Allez dans **Réglages Système › Confidentialité et sécurité**.
3. À côté de son nom, choisissez **Ouvrir quand même** et saisissez votre mot de
   passe.

La commande est dans le programme : `/Applications/Fauste Audio
Inspector.app/Contents/MacOS/fauste-inspect`. Pour le supprimer, mettez le
programme à la corbeille.

## La première analyse {#the-first-analysis}

1. Ouvrez **Fauste Audio Inspector**.
2. Déposez des fichiers ou un dossier entier sur la fenêtre, ou utilisez
   **Ajouter des fichiers** et **Ajouter un dossier**. L'analyse commence
   aussitôt.
3. Choisissez une piste dans la liste pour voir son résultat, ses raisons et son
   spectrogramme.

![La liste des pistes, chacune avec son résultat](../../images/guide/list.png)

Ensuite : [la fenêtre](window.md) et [ce que signifie chaque
résultat](results.md).

## Formats {#formats}

FLAC, ALAC, WAV, AIFF, CAF, WavPack, Monkey's Audio et DSD (DSF et DSDIFF). MP3,
AAC (M4A), Ogg Vorbis et Opus sont lus aussi, pour dire ce qu'ils sont.

Ne sont pas pris en charge : WavPack en mode hybride ou avec plus de deux
canaux, Opus avec plus de deux canaux, Monkey's Audio avec des échantillons à
virgule flottante, et le DSD compressé avec DST.
