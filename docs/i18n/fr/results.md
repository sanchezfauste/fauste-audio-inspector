# Ce que signifie chaque résultat

| Résultat | Ce qu'il signifie |
|---|---|
| **Aucun indice** | Les vérifications n'ont rien trouvé d'inhabituel. Ce n'est pas un certificat : voir [plus bas](#what-it-cannot-tell). |
| **Suspect** | Quelque chose d'inhabituel, qui a aussi des explications innocentes. |
| **Origine avec perte presque certaine** | Le son est très probablement passé par un MP3, un AAC ou un Ogg Vorbis. Deux types d'indices concordent. |
| **Endommagé** | Une partie du son manque, ou n'est pas ce qui a été encodé. |
| **Non évalué** | La vérification n'a pas été possible. La raison est donnée. |

Il ne dit jamais quelle est la probabilité qu'un fichier ne soit pas
authentique. Cela dépend de la fréquence de tels fichiers dans votre collection,
qu'aucun programme ne peut connaître. Il montre ce qu'il a mesuré, et ce que le
même résultat a donné sur des enregistrements d'origine connue.

## Intégrité {#integrity}

L'**intégrité** dit si le fichier est entier : **Intact**, **Endommagé** ou
**Invérifiable**. Seuls FLAC, WavPack et Monkey's Audio contiennent de quoi les
déclarer intacts. Être intact ne dit rien de l'origine du son.

![Une piste endommagée : ce qui manque, et où](../../images/guide/damaged.png)

## Ce qui est examiné {#what-it-looks-at}

- **Coupure.** Les formats avec perte jettent en général les sons les plus
  aigus. S'ils s'arrêtent net, toujours à la même fréquence, c'est noté.
  Certains enregistrements sont filtrés ainsi exprès : à elle seule, elle est
  donc seulement suspecte.
- **Alignement du codec.** Les formats avec perte découpent le son en blocs
  courts et arrondissent chacun d'eux. Cela laisse des traces, même dans un FLAC
  fait à partir d'eux.
- **Des hautes fréquences qui s'éteignent et se rallument**, bloc par bloc.
- **Suréchantillonnage.** Un fichier à 96 kHz dont le son s'arrête là où
  s'arrête celui d'un CD a pu être augmenté. Pour l'instant, ce n'est jamais
  plus que suspect.
- **DSD fait à partir d'un CD.** Un fichier DSD (d'un SACD) dont le son s'arrête
  là où s'arrête celui d'un CD a probablement été fait à partir d'un son comme
  celui d'un CD. Beaucoup de maisons de disques l'ont fait : c'est donc
  seulement suspect. Tout DSD a son propre bruit au-dessus de ce qui s'entend.
- **Bits effectifs.** Un fichier de 24 bits dont les 8 derniers sont toujours à
  zéro en contient 16.

## Ce qu'il ne peut pas dire {#what-it-cannot-tell}

![Une piste sans indice](../../images/guide/no-indications.png)

**Aucun indice** signifie que rien n'a été trouvé, pas qu'il n'y avait rien à
trouver.

- **Les fichiers avec perte de haute qualité, ou dont la fréquence
  d'échantillonnage a été changée ensuite**, peuvent passer inaperçus. L'Opus
  aussi, sauf par sa coupure.
- **Le suréchantillonnage de 44,1 à 48 kHz, ou fait avec un filtre doux.** Les
  tests n'en ont détecté aucun.
- **Qui l'a fait.** Une maison de disques peut publier une édition authentique
  faite à partir d'un master avec perte. C'est pourquoi il ne dit jamais qu'un
  fichier est faux.

Il a été testé avec les enregistrements d'un seul artiste : voir
l'[étalonnage](https://github.com/sanchezfauste/fauste-audio-inspector/blob/master/docs/technical/calibration.md).

## Que faire d'un fichier suspect {#what-to-do-with-a-suspicious-file}

- Comparez-le avec une autre édition, ou avec une copie du disque.
- Si vous l'avez acheté, demandez à la boutique d'où vient son master.
- Si seuls sa fréquence d'échantillonnage ou ses bits sont suspects, le fichier
  n'est pas moins bon qu'un autre à la fréquence plus basse ou avec moins de
  bits : il prend seulement plus de place.
- S'il est endommagé, téléchargez-le ou copiez-le de nouveau, et gardez l'ancien
  jusqu'à ce que vous ayez vérifié le nouveau.

Un résultat est un indice, pas une preuve. Ne vous fondez pas sur lui seul pour
accuser une personne ou un vendeur, ni pour supprimer un fichier.
