# Fauste Audio Inspector, Français.
# Written by a machine, and not yet read by a native speaker.

decimal-separator = ,

## The one result of a track

headline-damaged = Endommagé
headline-lossy = Origine avec perte presque certaine
headline-upsampled = Suréchantillonnage presque certain
headline-suspicious = Suspect
headline-not-assessed = Non évalué
headline-no-indications = Aucun indice

integrity-intact = Intact
integrity-damaged = Endommagé
integrity-cannot-be-verified = Invérifiable

## What was found, in a sentence

summary-damaged = Le fichier est endommagé : une partie de l’audio manque ou n’est pas ce qui a été encodé.
summary-lossy-almost-certain = Cet audio a très probablement été fait à partir d’un fichier avec perte ({ $codec }).
summary-lossy-suspicious = Quelque chose dans cet audio est typique des fichiers avec perte, mais a aussi des explications innocentes.
summary-lossy-clean = La recherche d’une origine avec perte n’a rien trouvé d’inhabituel.
summary-lossy-format = Ce fichier est dans un format avec perte : il n’y a pas d’origine avec perte à chercher.
summary-upsampled-almost-certain = Cet audio a très probablement été fait à { $source } kHz puis porté à { $rate } kHz.
summary-upsampled-suspicious = Cet audio a peut-être été fait à { $source } kHz puis porté à { $rate } kHz.
summary-dsd-from-pcm = Cet audio a peut-être été fait à { $source } kHz puis converti en DSD.
summary-padded = Seuls { $used } de ses { $stated } bits portent de l’information.
summary-no-indications = Les contrôles n’ont rien trouvé d’inhabituel. Cela ne prouve pas d’où vient l’audio.
summary-not-assessed-lossy = L’origine avec perte n’a pas pu être recherchée : { $reason }
summary-not-assessed-upsampled = Le suréchantillonnage n’a pas pu être recherché : { $reason }

reason-unknown-format = on ne sait pas si ce format est sans perte.
reason-too-short = la piste est trop courte.
reason-too-quiet = la piste est silencieuse ou presque.
reason-no-high-sound = la piste a trop peu de son dans les hautes fréquences examinées.
reason-repeating = le son de la piste se répète si exactement que le hasard ressemblerait à un indice.
reason-too-damaged = il y a trop peu d’audio intact à la suite.
reason-rate-not-covered = le contrôle ne couvre pas cette fréquence d’échantillonnage.
reason-rate-too-low = il n’est pas courant de porter quelque chose de plus bas à cette fréquence d’échantillonnage.

## Evidence

evidence-cutoff = Le son s’arrête net à { $khz } kHz.
evidence-framing = Il y a des traces semblables à celles d’un encodage { $codec }, toutes avec le même alignement.
evidence-framing-certain = Il y a des traces d’encodage { $codec }, toutes avec le même alignement.
evidence-holes = Les hautes fréquences, à partir de { $khz } kHz, s’éteignent et se rallument par blocs.
evidence-wall-empty = Le son s’arrête là où finit celui d’un enregistrement à { $source } kHz, et il n’y a rien au-dessus.
evidence-wall = Le son s’arrête là où finit celui d’un enregistrement à { $source } kHz, même s’il reste quelque chose au-dessus.
evidence-dsd-wall = Le son s’arrête là où finit celui d’un enregistrement à { $source } kHz. Au-dessus, il n’y a tout au plus que le bruit propre au DSD.
evidence-padded = { $unused ->
    [1] Le bit le plus bas de chaque échantillon est à zéro.
   *[other] Les { $unused } bits les plus bas de chaque échantillon sont à zéro.
}
evidence-gap = Il manque de l’audio entre { $from } et { $to }.
evidence-gap-short = Il manque { $ms } ms d’audio à { $at }.
evidence-corrupt = Il y a des données endommagées à { $at }.
evidence-truncated = Le fichier se termine trop tôt : il y a { $decoded } sur { $expected }.
evidence-truncated-short = Le fichier se termine trop tôt : il manque les dernières { $ms } ms.
evidence-incomplete = Le fichier devrait durer { $expected }, mais seuls { $decoded } ont pu être lus.
evidence-incomplete-short = Les dernières { $ms } ms du fichier n’ont pas pu être lues.
evidence-non-finite = { $count ->
    [1] Un échantillon n’est pas un nombre valide, à { $at }.
   *[other] { $count } échantillons ne sont pas des nombres valides, le premier à { $at }.
}
evidence-checksum = L’audio n’est pas ce qui a été encodé : sa somme de contrôle ne correspond pas.
evidence-more-faults = { $count ->
    [1] Il y a une autre erreur.
   *[other] Il y a { $count } autres erreurs.
}

share-throughout = Trouvé dans { $parts } des { $of } parties analysées ({ $percent } %), tout au long de la piste.
share-between = Trouvé dans { $parts } des { $of } parties analysées ({ $percent } %), entre { $from } et { $to }.

## What else could explain it

alternative-cutoff = L’enregistrement a été filtré au mastering, ou vient d’une source ancienne ou radiodiffusée.
alternative-framing = Le label l’a lui-même publié à partir d’un master avec perte, ou a utilisé un extrait avec perte dans le mixage.
alternative-holes = Une porte de bruit ou une forte réduction de bruit a été utilisée, ou la musique est synthétique et très clairsemée.
alternative-wall = Il a été enregistré ou masterisé à la fréquence inférieure, ou n’a pas de son à des fréquences aussi hautes.
alternative-dsd-wall = Le label a lui-même fait beaucoup de SACD ainsi, à partir de son master numérique. Ce n’est pas un défaut : le disque contient ce qu’avait le master.
alternative-padded-16 = Un master 16 bits a été livré dans un fichier plus grand. Le son est le même.
alternative-padded = Il a été enregistré ou traité avec { $used } bits, et stocké sur { $stated }. Le son est le même.
alternative-damaged = Le téléchargement ou la copie a été interrompu, ou le disque a des erreurs.

## What you can do

advice-compare = Comparez-le avec une autre édition, ou avec une extraction du disque.
advice-ask = Si vous l’avez acheté, demandez au vendeur d’où vient son master.
advice-original-rate = Si c’est le cas, inutile de le remplacer : il contient ce que contiendrait un fichier à la fréquence inférieure, en prenant plus de place.
advice-again = Téléchargez ou copiez à nouveau le fichier, et gardez celui-ci jusqu’à ce que le nouveau soit vérifié.
advice-nothing = Il n’y a rien à faire.
advice-other-check = Son origine peut encore être vérifiée autrement, par exemple en le comparant avec une autre édition.

## What the result cannot rule out

limit-high-bitrate-lossy = Les fichiers avec perte de haute qualité peuvent laisser trop peu de traces pour être remarqués.
limit-resampled-lossy = Un changement de fréquence d’échantillonnage efface la plupart des traces d’un fichier avec perte.
limit-not-covered-codecs = Il n’y a pas de contrôle spécifique pour certains codecs, comme Opus.
limit-framing-not-covered = Au-dessus de 48 kHz, on ne cherche pas de traces de codecs, seulement une coupure.
limit-hidden-padding = Un changement de volume ou un bruit ajouté peuvent cacher qu’un fichier avait moins de bits.
limit-gentle-upsampling = Un suréchantillonnage avec un filtre doux, ou d’une source sans hautes fréquences, n’est pas remarqué.
limit-dsd-noise = Tout DSD a du bruit au-dessus de ce qui s’entend : à partir d’environ 25 kHz en DSD64, et plus haut dans les autres. Ce n’est pas un défaut, mais cela peut cacher ce qu’il y a d’autre.
limit-dsd-source = Un DSD fait à partir d’un enregistrement numérique à haute fréquence d’échantillonnage, ou avec un filtre doux, n’est pas remarqué.
limit-coverage = { $parts } des { $of } parties de la piste ont pu être examinées.
limit-intact = Intact signifie seulement que le fichier contient ce qui y a été encodé, d’où que cela vienne.
limit-cannot-be-verified = Le fichier ne porte pas de somme de contrôle de son audio : un petit changement ne peut donc pas être exclu. La plupart des formats n’en ont pas.

## How reliable the result is

calibration-lossy = { $count ->
    [0] Dans des tests avec { $tracks } pistes authentiques de { $albums } albums, aucune n’a donné ce résultat.
   *[other] Dans des tests avec { $tracks } pistes authentiques de { $albums } albums, ce résultat est sorti { $count } fois.
}
calibration-one-artist = Toutes étaient d’un seul artiste. Aucune autre musique n’a été testée, et elle pourrait se comporter autrement.
calibration-filtered = Mais quand un filtre raide à 20 kHz a été appliqué à ces mêmes pistes, toutes l’ont donné.
calibration-other-format = Aucun enregistrement authentique comme celui-ci n’a été testé : tous étaient à 44,1 kHz et 16 bits.
calibration-upsampled = Le contrôle du suréchantillonnage n’a pas été testé avec des enregistrements haute résolution authentiques.

## Files that could not be analysed

error-io = Le fichier n’a pas pu être lu : { $error }
error-unsupported = Le format n’est pas pris en charge.
error-stereo-flac-32 = Le FLAC stéréo 32 bits n’est pas encore pris en charge.
error-hybrid-wavpack = Le WavPack avec perte, ou avec un fichier de correction, n’est pas pris en charge.
error-multichannel-wavpack = Le WavPack à plus de deux canaux n’est pas pris en charge.
error-dsd-wavpack = Le DSD dans un WavPack n’est pas pris en charge.
error-float-monkeys-audio = Monkey's Audio avec des échantillons en virgule flottante n’est pas pris en charge.
error-compressed-dsd = Le DSD compressé avec DST n’est pas pris en charge.
error-multichannel-opus = L’Opus à plus de deux canaux n’est pas pris en charge.
error-no-audio = Le fichier ne contient pas d’audio.
error-malformed = Le fichier est mal formé : { $error }
error-crashed = Le fichier n’a pas pu être analysé à cause d’une erreur de l’application.
error-changed = Le fichier a changé depuis son analyse. Analysez-le à nouveau.
error-no-window =
    La fenêtre n’a pas pu s’ouvrir : { $error }
    Elle a besoin d’un pilote graphique avec OpenGL 2 ou plus récent, qui manque sur certaines machines virtuelles et certains bureaux à distance. La commande fauste-inspect fonctionne sans lui.

## Headings of the explanation

heading-why = Pourquoi ?
heading-alternatives = Qu’est-ce qui pourrait aussi l’expliquer ?
heading-advice = Que puis-je faire ?
heading-limits = Ce que cela ne peut pas exclure
heading-calibration = Est-ce fiable ?

## Worth a listen: what may be damage in the sound itself

heading-listen = À écouter
heading-album = Son album
summary-worth-a-listen = Rien d’inhabituel n’a été trouvé sur l’origine de l’audio, mais quelque chose mérite une écoute.
listen-dropouts = { $count ->
    [1] Le son tombe un instant dans le silence complet à { $times }. C’est peut-être le saut d’une mauvaise copie, ou une partie de la musique.
   *[other] Le son tombe un instant dans le silence complet { $count } fois : { $times }. Ce sont peut-être les sauts d’une mauvaise copie, ou une partie de la musique.
}
listen-dropouts-habit = Le son tombe un instant dans le silence complet { $count } fois. Un tel nombre fait en général partie de la musique.
listen-stuck = { $count ->
    [1] L’onde reste figée un instant à { $times }. C’est peut-être une erreur de copie, ou une partie de la musique.
   *[other] L’onde reste figée un instant { $count } fois : { $times }. Ce sont peut-être des erreurs de copie, ou une partie de la musique.
}
listen-stuck-habit = L’onde reste figée un instant { $count } fois. Un tel nombre fait en général partie de la musique.
listen-clicks = { $count ->
    [1] Il y a peut-être un clic à { $times } : un seul échantillon n’est pas à sa place.
   *[other] Il y a peut-être { $count } clics : { $times }. Dans chacun, un seul échantillon n’est pas à sa place.
}
listen-clicks-habit = Il y a { $count } échantillons isolés qui ne sont pas à leur place. Un tel nombre fait en général partie de la musique, ou vient d’un vinyle.

## How a track was mastered

heading-mastering = Comment est-ce masterisé ?
mastering-silent = La piste est silencieuse : il n’y a rien à mesurer.
mastering-too-short = La piste est trop courte, ou a trop peu de son, pour mesurer sa plage dynamique.
mastering-pushed = Ses crêtes dépassent peu du reste du son : elle est forte, avec une plage dynamique faible. C’est courant dans la musique poussée pour sonner fort.
mastering-narrow = Ses crêtes dépassent peu du reste du son : elle a une plage dynamique faible. C’est aussi le cas des sons tenus, comme ceux d’un orgue.
mastering-moderate = Ses crêtes dépassent un peu du reste du son : elle a une plage dynamique moyenne.
mastering-wide = Ses crêtes dépassent beaucoup du reste du son : elle a une plage dynamique élevée. C’est courant quand le volume n’a pas été poussé.
mastering-clipped = { $count ->
    [1] Le sommet de l’onde est coupé à plat à un endroit, à { $at }. Cela peut s’entendre comme de la dureté, ou être voulu.
   *[other] Les sommets de l’onde sont coupés à plat à { $count } endroits, le premier à { $at }. Cela peut s’entendre comme de la dureté, ou être voulu.
}
mastering-over-limit = Entre ses échantillons, l’onde dépasse la limite de { $db } dB, à { $at }. Certains appareils y saturent.
mastering-samples-over-limit = L’onde dépasse la limite de { $db } dB, à { $at }. Certains appareils y saturent.
mastering-mono = Les deux canaux sont identiques : c’est du mono, stocké en stéréo.
mastering-silent-left = Le canal gauche est silencieux du début à la fin.
mastering-silent-right = Le canal droit est silencieux du début à la fin.
mastering-quieter-left = Le canal gauche est en moyenne { $db } dB moins fort que le droit.
mastering-quieter-right = Le canal droit est en moyenne { $db } dB moins fort que le gauche.
mastering-opposite = Les canaux s’annulent en partie : cela peut sonner creux en stéréo, et perdre beaucoup en mono.
mastering-offset = L’onde est décentrée de { $percent } % de l’échelle. Cela ne s’entend pas, mais laisse moins de place aux crêtes.
album-mastering = La plage dynamique de l’ensemble est de DR { $dr }. Ses pistes vont de { $low } à { $high } LUFS.

## A folder and its papers (rip logs and checksum files)

album-matches = Correspond à ce qui a été consigné
album-matches-note = L’audio n’a pas changé depuis cette extraction. Cela ne dit pas si l’extraction était bonne, ni comment le disque a été fait.
album-matches-line = { $count ->
    [1] { $paper } : l’audio de sa seule piste est exactement ce qu’il consigne.
   *[other] { $paper } : l’audio de ses { $count } pistes est exactement ce qu’il consigne.
}
album-matches-in-part = Correspond en partie
album-matches-part-line = { $paper } : l’audio de { $count } de ses { $total } pistes est exactement ce qu’il consigne.
album-others = Il consigne aussi que { $count } autres extractions étaient identiques.
album-files-match-line = { $count ->
    [1] { $paper } : le seul fichier qu’il nomme est exactement celui qu’il consigne.
   *[other] { $paper } : les { $count } fichiers qu’il nomme sont exactement ceux qu’il consigne.
}
album-differs = Diffère de ce qui a été consigné
album-differs-note = Un fichier endommagé, un changement de volume, un silence rogné, un autre pressage du disque ou un journal venu d’une autre copie l’expliquent aussi.
album-differs-line = { $paper } : l’audio n’est pas ce qu’il consigne dans : { $tracks }.
album-differs-rest = { $count ->
    [1] Dans une autre piste, il l’est.
   *[other] Dans { $count } autres, il l’est.
}
album-other-audio-line = { $paper } parle d’un autre audio : aucune piste d’ici n’est ce qu’il consigne.
album-not-found-line = { $paper } : aucune des pistes qui ont pu être comparées n’est l’une de celles qu’il consigne. Il n’y en a pas autant qu’il le dit, ou certaines n’ont pas pu être lues : cela ne prouve rien.
album-disc-differs-line = { $paper } : il n’a qu’une somme pour tout le disque, et ce n’est pas celle de ces fichiers réunis. Des pauses enregistrées autrement suffisent : cela ne prouve rien.
album-files-differ = Fichiers modifiés depuis
album-files-differ-note = Modifier les étiquettes d’un fichier suffit à le changer. Cela ne veut pas dire que son contenu sonore a changé.
album-files-differ-line = { $paper } : ces fichiers ne sont pas exactement ceux qu’il consigne : { $tracks }.
album-nothing = Rien à comparer
album-nothing-line = { $paper } : rien ici ne peut y être comparé. Les journaux d’extraction ne parlent que d’audio de qualité CD.
album-nothing-files-line = { $paper } : aucun des fichiers d’ici n’a pu y être comparé.
album-paper-too-large = { $paper } n’a pas été lu : il est trop grand.
album-paper-unreadable = { $paper } n’a pas pu être lu.
album-missing = { $count ->
    [1] { $paper } parle aussi d’une piste qui n’est pas ici : { $tracks }.
   *[other] { $paper } parle aussi de { $count } pistes qui ne sont pas ici : { $tracks }.
}
album-missing-files = { $count ->
    [1] { $paper } nomme aussi un fichier qui n’est pas ici.
   *[other] { $paper } nomme aussi { $count } fichiers qui ne sont pas ici.
}
album-ends-unknown = AccurateRip laisse de côté les premiers et les derniers instants d’un disque (un quinzième de seconde), et { $paper } ne les confirme pas dans : { $tracks }.
album-extra = { $paper } ne dit rien de : { $tracks }.
album-not-compared = Ces pistes n’ont pas pu être comparées avec { $paper } : { $tracks }.
album-cut = À écouter
album-cut-at-end = Le son s’arrête brusquement à la fin de : { $tracks }. Elles sont peut-être incomplètes, ou faites pour finir ainsi.
album-not-alike = Pas toutes semblables
album-odd-format = Pas dans le format des autres : { $tracks }.
album-odd-rate = Pas à la fréquence d’échantillonnage des autres : { $tracks }.
album-odd-bits = Pas avec les bits des autres : { $tracks }.
album-odd-lossy = La recherche d’une origine avec perte n’a pas donné le résultat des autres dans : { $tracks }.

## Command line

cli-about = Examine des fichiers audio et explique ce que montre leur son. Les fichiers sont seulement lus, et rien ne quitte cet ordinateur.
cli-paths = Des fichiers, ou des dossiers avec tout leur contenu
cli-why = Expliquer chaque résultat en entier
cli-lang = Langue des résultats : { $languages }
cli-jobs = Fichiers analysés en même temps
cli-help = Afficher cette aide
cli-version = Afficher la version
cli-exit-codes = Code de sortie : 0 si rien n’a été trouvé ou si un fichier n’a pas pu être évalué, 1 si un fichier est suspect ou endommagé, ou si son audio n’est pas ce que consigne un journal d’extraction, 2 si un fichier n’a pas pu être analysé.
cli-no-audio = Il n’y a pas de fichiers audio ici.
cli-unknown-language = La langue { $tag } n’existe pas. Les voici : { $languages }
cli-folder = Dossier { $name }
cli-not-analysed = Non analysé

## The window

app-add-files = Ajouter des fichiers
app-add-folder = Ajouter un dossier
app-cancel = Annuler
app-clear = Vider la liste
app-again = Analyser à nouveau
app-remove = Retirer de la liste
app-remove-help = Le fichier lui-même n’est pas touché.
app-progress = { $done } sur { $all }
app-listing = Lecture des dossiers…
app-empty-title = Déposez ici un album ou des fichiers
app-empty-text = Ils sont examinés sur cet ordinateur, et jamais modifiés.
app-drop = Déposez pour ajouter
app-choose = Choisissez une piste pour voir son résultat.
app-show = Montrer
app-show-help = Le montrer sur le spectrogramme
app-waiting = En attente
app-waiting-text = Ce fichier attend d’être analysé, ou est en cours d’analyse.
app-cancelled = Annulé
app-cancelled-text = Son analyse a été annulée. Ajoutez-le à nouveau pour l’analyser.
app-audio-files = Fichiers audio
app-integrity = Intégrité : { $result }
app-integrity-kept = Intégrité : { $result }, à sa dernière lecture

app-channels = Canaux
app-channel-mean = Tous les canaux
app-channel = Canal { $n }
app-zoom-in = Agrandir le temps
app-zoom-out = Réduire le temps
app-zoom-in-hz = Agrandir la fréquence
app-zoom-out-hz = Réduire la fréquence
app-zoom-reset = Tout montrer
app-spectrogram = Spectrogramme
app-spectrogram-help = Le temps de gauche à droite, la fréquence de bas en haut ; plus c’est clair, plus c’est fort. La molette agrandit le temps, Ctrl et la molette agrandissent la fréquence, et glisser déplace. Au clavier : + et − pour le temps, Page haut et Page bas pour la fréquence, les flèches pour se déplacer et 0 pour tout voir.
app-spectrogram-working = Calcul du spectrogramme…
app-spectrogram-closer-failed = Le spectrogramme ne peut pas être montré de plus près : { $error }
app-spectrogram-crashed = une erreur s’est produite dans l’application.
app-spectrogram-failed = Le spectrogramme ne peut pas être montré : { $error }
app-readout = { $time } · { $khz } kHz · { $db } dBFS

app-loudness = Sonie
app-loudness-picture = Sonie au fil de la piste, entre { $low } et { $high } LUFS
app-spectrum = Spectre moyen
app-spectrum-picture = Spectre moyen, avec le plus de son autour de { $hz }
app-picture-nothing = Il n’y a rien à dessiner : la piste est silencieuse ou trop courte, ou son format ne peut pas être mesuré.
app-whole-track = Toute la piste

app-close = Fermer
app-settings = Réglages
app-language = Langue
app-language-system = Celle du système
app-threads = Fichiers analysés en même temps
app-threads-automatic = Automatique
app-threads-help = Moins de fichiers en même temps laissent l’ordinateur plus libre pour autre chose. Le changement vaut pour les fichiers ajoutés ensuite.
app-range-low = Spectrogramme, niveau le plus sombre
app-range-high = Spectrogramme, niveau le plus clair
app-find = Chercher par nom
app-show-what = Que montrer
app-show-all = Tout ({ $n })
app-show-attention = À vérifier ({ $n })
app-show-listen = À écouter ({ $n })
app-show-not-assessed = Non évalué ({ $n })
app-nothing-found = Aucune piste ne correspond.
app-keep-list = Garder la liste pour la prochaine fois
app-keep-list-help = La liste est gardée sur cet ordinateur, avec les chemins de ce que vous avez ajouté. Ses dossiers sont relus chaque fois.
app-stored = Résultats gardés
app-stored-help = Les résultats sont gardés sur cet ordinateur pour ne pas analyser à nouveau un fichier qui n’a pas changé. Ils ne contiennent aucun nom.
app-stored-none = Il n’y en a pas
app-stored-forget = Les oublier ({ $mb } Mo)
app-settings-unsaved = Les réglages ne peuvent pas être enregistrés, et dureront jusqu’à la fermeture de l’application : { $error }
app-settings-unreadable = Les réglages enregistrés n’ont pas pu être lus : les réglages habituels sont utilisés.
app-about = À propos
app-version = Version { $version }
app-licence = Licence :
app-disclaimer-evidence = Un résultat est un indice, pas une preuve. L’application décrit à quoi ressemble un signal ; elle ne peut pas savoir qui a fait un fichier, ni pourquoi. Ne vous fondez pas seulement sur un résultat pour accuser une personne ou un vendeur, demander un remboursement ou jeter un fichier.
app-disclaimer = Développé avec une aide importante d’outils d’IA. Il peut contenir des erreurs et est fourni sans aucune garantie : vous l’utilisez à vos risques.
app-notices = Il comprend ces composants et bibliothèques Rust libres, chacun sous sa propre licence :
app-notices-open = Licences des bibliothèques

heading-figures = Tous les chiffres

figure-length = Durée
figure-checksum = Somme de contrôle
figure-cutoff = Fréquence de coupure
figure-framing = Alignement du codec
figure-holes = Trous dans les hautes fréquences
figure-wall = Suréchantillonnage
figure-bits = Bits effectifs
figure-framing-parts = Parties examinées pour l’alignement du codec
figure-cutoff-parts = Parties examinées pour la coupure
figure-dr = Plage dynamique (DR)
figure-loudness = Sonie
figure-loudest = Les 3 secondes les plus fortes
figure-loudness-range = Plage de sonie (LRA)
figure-true-peak = Crête vraie
figure-sample-peak = Crête des échantillons
figure-plr = De la sonie à la crête (PLR)
figure-clipping = Crêtes coupées
figure-correlation = Ressemblance des canaux (de −1 à 1)
figure-balance = Canal gauche par rapport au droit
figure-offset = Onde décentrée
figure-quietest = Moment le plus faible
figure-thresholds = Version de l’étalonnage
figure-none = non trouvé
figure-not-examined = non examiné

value-checksum-match = correspond
value-checksum-mismatch = ne correspond pas
value-checksum-missing = n’a pas pu être comparée
value-cutoff = { $khz } kHz, chute de { $db } dB
value-framing = { $codec }, score { $score }
value-from = à partir de { $khz } kHz
value-at = { $value }, à { $at }
value-clipping = { $count ->
    [1] 1 endroit, de { $longest } échantillons
   *[other] { $count } endroits, jusqu’à { $longest } échantillons
}
value-of = { $parts } sur { $of }

format-bits = { $count } bits
format-pcm = PCM
format-float = virgule flottante

## Terms explained. The words are separated by bars.

term-lossy = avec perte
term-lossy-help = Les formats avec perte, comme le MP3 et l’AAC, jettent une partie du son pour prendre moins de place. Elle ne revient pas quand le fichier est converti en un format sans perte.
term-dsd = DSD
term-dsd-help = La façon dont les disques SACD stockent le son : des échantillons d’un seul bit, des millions de fois par seconde. Il est examiné après conversion en échantillons ordinaires.
term-upsampling = suréchantillonnage|porté à
term-upsampling-help = Passer l’audio à une fréquence d’échantillonnage plus haute que celle d’origine. Le fichier grossit, et aucun détail n’est gagné.
term-traces = traces
term-traces-help = Les codecs arrondissent le son d’une manière qui leur est propre. Cet arrondi peut encore être mesuré après conversion du fichier dans un autre format.
term-alignment = même alignement
term-alignment-help = Les codecs découpent le son en blocs égaux. Leurs traces n’apparaissent que si le fichier est lu là où commencent ces blocs : les trouver toujours au même endroit n’est guère un hasard.
term-cutoff = s’arrête net|coupure
term-cutoff-help = La fréquence au-dessus de laquelle il n’y a pas de son. Les formats avec perte coupent souvent les sons les plus aigus, les plus difficiles à entendre. Certains enregistrements sont aussi filtrés ainsi.
term-khz = kHz
term-khz-help = Des milliers de vibrations par seconde. Plus il y en a, plus le son est aigu. Les jeunes entendent jusqu’à environ 20 kHz, et les adultes moins.
term-checksum = somme de contrôle
term-checksum-help = Un nombre calculé à partir de l’audio à la création du fichier. Si l’audio change, il ne correspond plus.
term-bits = bits
term-bits-help = La finesse avec laquelle chaque échantillon est stocké. Un CD en utilise 16. En avoir plus ne fait que baisser un bruit déjà très faible.
term-master = master|masterisé|mastering
term-master-help = La version finale d’un enregistrement, à partir de laquelle on fait les copies.
term-dynamics = plage dynamique
term-dynamics-help = De combien les crêtes dépassent les passages les plus forts. Quand elle est faible, le son est dense et égal ; quand elle est élevée, les percussions et les attaques ont plus de place. Aucune n’est meilleure en soi.
term-dr = DR
term-dr-help = La plage dynamique en décibels, telle qu’elle est publiée pour beaucoup d’albums. Elle se compare entre éditions du même album. Un vinyle ou une copie filtrée peuvent donner un chiffre plus élevé avec le même master.
term-lufs = LUFS
term-lufs-help = L’unité de la sonie, l’intensité telle qu’elle est perçue. Plus c’est près de zéro, plus c’est fort. Les services d’écoute en ligne diffusent en général autour de −14.
term-lra = LRA
term-lra-help = Plage de sonie : combien la sonie change au fil de la piste, entre les passages faibles et les passages forts.
term-dbtp = dBTP
term-dbtp-help = Le point le plus haut de l’onde une fois transformée en son, aussi entre les échantillons. Au-dessus de 0, certains appareils saturent.
term-mono = mono
term-mono-help = Le même son dans les deux enceintes. Beaucoup d’enregistrements anciens sont ainsi.

# Below a saved report or picture.
report-signature = Fauste Audio Inspector { $version } · Des indices, pas des preuves

# Saving a result.
app-save = Enregistrer
app-save-track = Rapport de cette piste
app-save-album = Rapport de son album
app-save-picture = Image
app-saving = Enregistrement…
app-saved = Enregistré dans { $place }
app-not-saved = Impossible d’enregistrer : { $error }

## Comparer à l’oreille

app-listen = Comparer à l’oreille
app-listen-help = Écoutez un passage de cette piste à côté d’une autre version. Entre les deux, seul le son change.
app-listen-start = Passage à partir de
app-listen-with = Comparer avec
app-listen-mp3 = Son MP3 à { $kbps } kbps
app-listen-prepare = Préparer
app-listen-preparing = Préparation…
app-listen-free = Écoutez-les autant de fois que vous voulez : A est cette piste et B est { $other }.
app-listen-mp3-name = son MP3 à { $kbps } kbps
app-listen-stop = Arrêter
app-listen-volume = Volume
app-listen-converted = Les deux sont lues à { $khz } kHz. Ce qui a une autre fréquence est converti.
app-listen-levelled = La plus forte est baissée au niveau de l’autre.
app-listen-start-test = Commencer le test à l’aveugle
app-listen-change = Choisir autre chose
app-listen-test-help = À chaque tour, X est A ou B, au hasard. Dites lequel des deux. Vous saurez à la fin ce qu’il en est.
app-listen-round = Tour { $n } sur { $rounds }
app-listen-x-is-a = X est A
app-listen-x-is-b = X est B
app-listen-leave = Quitter le test
app-listen-score = Vous avez eu raison { $right } fois sur { $rounds }.
app-listen-chance = Quelqu’un qui répond au hasard fait aussi bien ou mieux dans { $percent } % des cas.
app-listen-told = Vous les distinguez dans ce passage, avec ce matériel.
app-listen-maybe = Vous les distinguez probablement. Un autre test le rendrait plus sûr.
app-listen-not = Cela ne montre pas que vous les distinguez. Cela ne prouve pas non plus qu’il n’y a rien à entendre.
app-listen-again = Un autre test
app-listen-lost = Le périphérique audio ne répond plus.
listen-error-channels = Seules les pistes à un ou deux canaux peuvent être comparées.
listen-error-short = Le passage dure moins d’une seconde.
listen-error-silence = Le passage est silencieux. Choisissez-en un autre.
listen-error-rate = Seules les pistes à 32, 44,1 ou 48 kHz peuvent être comparées avec leur MP3. Comparez-la avec une autre piste.
listen-error-strange = L’un des fichiers déclare une fréquence d’échantillonnage, ou contient un niveau, qu’aucun son n’a.
listen-error-crashed = Les deux sons n’ont pas pu être préparés à cause d’une erreur de l’application.
listen-error-different = Elles ne semblent pas être le même enregistrement, ou elles commencent à plus de deux secondes d’écart.
listen-error-encoder = Le MP3 n’a pas pu être fait : { $error }
listen-error-no-device = Il n’y a pas de périphérique audio.
listen-error-device = Le périphérique audio ne fonctionne pas : { $error }
