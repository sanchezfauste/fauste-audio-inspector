# Solució de problemes

## Windows o macOS es neguen a obrir-lo {#windows-or-macos-refuse-to-open-it}

Els programes no estan signats. A [Primers passos](getting-started.md#windows)
es diu què cal triar.

## La finestra no s'obre {#the-window-does-not-open}

Necessita un controlador gràfic amb OpenGL 2 o més nou. Algunes màquines
virtuals i escriptoris remots no en tenen: allà, fes servir
[l'ordre](command-line.md).

## Arrossegar fitxers no fa res {#dropping-files-does-nothing}

Passa en escriptoris Linux amb Wayland i sense XWayland. Fes servir **Afegeix
fitxers** i **Afegeix una carpeta**.

## Un fitxer no s'ha avaluat {#a-file-is-not-assessed}

La raó és a la seva explicació. Les habituals són que està en silenci, que és
massa curt o que està en un format amb pèrdua, on no hi ha cap origen amb pèrdua
per buscar. Si no es va poder obrir, mira quins
[formats](getting-started.md#formats) no s'admeten.

## Una gravació autèntica és sospitosa {#a-genuine-recording-is-suspicious}

Pot passar: algunes es filtren de manera abrupta expressament. Llegeix **Què més
ho podria explicar?** i compara-la amb una altra edició. A més, és l'avís més
útil que hi ha:
[explica'ns](https://github.com/sanchezfauste/fauste-audio-inspector/issues) què
va mostrar el programa i com saps d'on ve el fitxer. No hi adjuntis àudio amb
drets d'autor.

## Un fitxer ha canviat, però el seu resultat no {#a-file-has-changed-but-its-result-has-not}

Un resultat es conserva mentre la mida i la data del fitxer siguin les mateixes.
Tria **Torna a analitzar**.

## Comparar d'oïda no sona {#comparing-by-ear-has-no-sound}

Sona al dispositiu que fa servir el teu sistema. Tria'n un altre a la
configuració de so del sistema i torna a preparar el passatge.

## Alguns noms es veuen com a quadrats {#some-names-are-shown-as-boxes}

Cap tipus de lletra del teu sistema no té aquelles lletres. Instal·la'n un que
les tingui i torna a obrir el programa. No afecta res més.

## Informar d'un problema {#reporting-a-problem}

Els registres són a la carpeta `logs`: consulta [Dades i
privadesa](data-and-privacy.md#where). Poden contenir camins dels teus fitxers,
així que mira-te'ls abans de compartir-los.
