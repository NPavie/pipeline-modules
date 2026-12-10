# Spécification — Ajout du moteur de synthèse vocale ElevenLabs (et socle multi-moteurs)

# Status

OK : Implémenté par Google Neon.

## 1. Contexte et objectif

Ce dépôt (`rs-synthesize-acapela`) est un workspace Cargo qui synthétise des fichiers de phrases (texte brut, JSON `{ "id": "phrase" }` ou DTBook XML) en fichiers audio **MP3** accompagnés de leurs fichiers de synchronisation (**JSON** ou **SMIL 1.0** pour DTBook avec `--smil`), actuellement uniquement via le moteur local Acapela (`crates/acapela`, Linux uniquement).

L'objectif sur cette branche (`elevenlabs`) est de :

1. **Mettre en place un socle commun multi-moteurs** en extrayant dans un nouveau crate partagé (ex. `crates/tts-core`) la logique indépendante du moteur de synthèse afin de pouvoir brancher facilement d'autres moteurs alternatifs par la suite.
2. **Implémenter un moteur de synthèse alternatif basé sur l'API ElevenLabs** dans un crate dédié (`crates/elevenlabs`), capable de produire exactement le même type de résultats qu'Acapela — en particulier des paires **`.mp3` + `.smil`** (ou `.json`) à partir d'un **DTBook XML** permettant une lecture synchronisée phrase par phrase entre le texte et l'audio.
3. **Étendre la CLI `crates/synthesize`** pour exposer ce nouveau moteur via `--elevenlabs` (et une commande `help`), tout en rendant **toute la chaîne `--elevenlabs` (encodage MP3 LAME inclus) fonctionnelle en multiplateforme (Windows et Linux)**, sans régression sur le moteur Acapela existant sous Linux.

---

## 2. Architecture cible du workspace

### 2.1. Réorganisation des crates

- Déplacer le crate squelette actuellement présent dans `elevenlabs/` vers **`crates/elevenlabs/`** (pour respecter la convention du workspace décrite dans `AGENTS.md`).
- Créer un crate partagé **`crates/tts-core/`** regroupant les modules agnostiques du moteur actuellement situés dans `crates/acapela/src/` :
  - Types de domaine : `AudioFile`, `SentenceMark`, `SAMPLE_RATE` (`22050.0`), `pcm_duration_ms` (`types.rs`).
  - Parsing d'entrées et construction des jobs : `input.rs`, `dtbook.rs` (`SentenceInput`, `DtbookLot`, `DtbookLotItem`, `parse_dtbook_lots`, `parse_dtbook_lots_detailed`, `lot_output_stem`, `looks_like_xml`, `build_synthesis_jobs`).
  - Génération des sorties synchronisées : `json.rs` (`audio_files_to_json`, `audio_files_to_json_with_ids`), `smil.rs` (`lot_to_smil`).
  - Encodage MP3 LAME (`encode_mp3_raw`) — voir section 2.2.
  - Si pertinent, un trait ou une interface commune de moteur de synthèse (ex. `TtsEngine`) facilitant l'intégration future d'autres moteurs.
- **`crates/acapela`** dépend de `tts-core` et **ré-exporte** les types et fonctions publics déjà exposés aujourd'hui afin de préserver la rétrocompatibilité et tous les comportements historiques documentés dans `AGENTS.md` (batching 4095/64000, `\mrk=`, `\vce=speaker`, `lexicon.dic`, `manon22k`, etc.).
- **`crates/elevenlabs`** dépend de `tts-core` (et ne dépend **pas** de `acapela` ni de `nscube-sys`).

### 2.2. Encodage MP3 LAME multiplateforme (Windows + Linux)

- Aujourd'hui, `crates/lame-sys` et `crates/acapela/src/mp3.rs` sont compilés uniquement sous Linux (`#[cfg(target_os = "linux")]`, liaison dynamique `-lmp3lame`).
- Pour que toute la chaîne `--elevenlabs` fonctionne **sur Windows et Linux**, l'encodage PCM → MP3 avec LAME doit être disponible sur les deux plateformes, avec des paramètres identiques à Acapela :
  - **Entrée** : PCM 16-bit signé little-endian, mono, 22 050 Hz.
  - **Sortie** : MP3 CBR (VBR désactivé), mono, 22 050 Hz.
- L'agent devra évaluer et proposer dans son plan la meilleure stratégie d'intégration LAME multiplateforme (par exemple : utiliser un crate embarquant les sources C de LAME tel que `mp3lame-encoder` pour Windows/macOS ou pour toutes les plateformes, ou conserver `lame-sys` sous Linux et utiliser un encodeur LAME compilé depuis les sources sur les autres OS), en tenant compte de la simplicité de build et de la compatibilité avec Acapela sous Linux.

---

## 3. Configuration `.env` pour ElevenLabs

La clé API, le modèle et l'identifiant de voix sont chargés depuis un fichier `.env` (avec prise en charge standard des variables d'environnement système en priorité ou complément, par exemple via `dotenvy`) selon le format suivant :

```env
ELEVENLABS_KEY=thekey
ELEVENLABS_MODEL=eleven_flash_v2_5
ELEVENLABS_VOICE=voiceidtoget
```

Exigences sur la configuration :
- Lire explicitement **`ELEVENLABS_KEY`** (ne pas supposer la variable par défaut du SDK `ELEVENLABS_API_KEY`, ou documenter un éventuel fallback si pertinent).
- Pour la sous-commande `synthesize --elevenlabs voice`, seule **`ELEVENLABS_KEY`** est obligatoire (`ELEVENLABS_MODEL` et `ELEVENLABS_VOICE` ne doivent pas bloquer le listage des voix).
- Pour la synthèse, `ELEVENLABS_KEY`, `ELEVENLABS_MODEL` et `ELEVENLABS_VOICE` sont requis ; toute variable manquante ou vide doit produire un message d'erreur explicite en français.
- **Point d'attention critique** : charger le fichier `.env` depuis le répertoire courant d'invocation (avec fallback éventuel à côté de l'exécutable) **avant** tout changement de répertoire de travail (dans `crates/synthesize/src/main.rs`, le chemin Acapela fait `env::set_current_dir(exe_dir)` pour trouver `lexicon.dic` ; le chemin `--elevenlabs` ne doit pas en être affecté).

---

## 4. Spécification du crate `crates/elevenlabs`

Le SDK `elevenlabs-rust-sdk = "1.0.0"` est déjà déclaré dans `elevenlabs/Cargo.toml` et résolu dans `Cargo.lock`. L'agent devra inspecter l'API réelle exposée par cette version du SDK (client async / `tokio`, endpoints `voices` et `text-to-speech/{voice_id}/with-timestamps`, paramètre `output_format = pcm_22050`, structure `alignment`, etc.) et signaler dans son plan toute limitation ou contournement nécessaire.

### 4.1. Récupération des voix disponibles

Exposer une fonction permettant de lister les voix disponibles pour le compte associé à `ELEVENLABS_KEY`, retournant pour chaque voix au minimum :
- son nom (`name`),
- son code langue (extrait des métadonnées ElevenLabs telles que `labels` / `verified_languages`, avec une valeur de repli propre comme `"unknown"` si non renseigné),
- son identifiant (`voice_id`).

### 4.2. Nettoyage et préparation des phrases

Avant l'envoi à l'API ElevenLabs, chaque phrase passe par une fonction pure et testable de nettoyage :
- Supprimer les caractères spéciaux susceptibles de provoquer des hallucinations lors de la synthèse, notamment **`*`** (centraliser la liste des caractères filtrés pour pouvoir l'enrichir facilement).
- Supprimer ou normaliser en espaces tout retour à la ligne interne (`\r`, `\n`) dans une phrase afin que **`\n`** reste un séparateur de fin de phrase strictement fiable.
- **Préservation des phrases vides après nettoyage** :
  - Une phrase qui devient vide après nettoyage (ex. `""` ou `"***"`) **doit rester indexée** dans la sortie finale (`AudioFile.sentences`) afin de conserver un alignement exact 1-pour-1 avec les identifiants de phrases (`SentenceInput.ids` et `DtbookLot.items`).
  - **Vigilance API** : ElevenLabs peut fusionner ou ignorer des `\n` consécutifs (`\n\n`), ou générer des bruits parasites sur des lignes vides. Le plan devra donc prévoir :
    1. une stratégie robuste côté client (ex. conserver la table de correspondance des indices de phrases d'origine `1..=N`, ne transmettre à l'API que les phrases non vides séparées/terminées par `\n`, et réinsérer des `SentenceMark` de durée nulle à la position PCM courante pour les phrases vides — ainsi que court-circuiter les lots entièrement vides comme un lot 1 DTBook sans `<sent>` avant `<h1>` sans faire d'appel API) ;
    2. une vérification en test d'intégration du comportement réel d'ElevenLabs sur les `\n` en fin de phrase dans `alignment.characters`.

### 4.3. Découpage en lots de synthèse (batching)

Un job (un fichier texte/JSON ou un lot DTBook) peut dépasser la limite de caractères d'un appel API ElevenLabs. Le découpage en lots (« batches ») de phrases à synthétiser doit :
- Déterminer la limite maximale selon `ELEVENLABS_MODEL` d'après la documentation officielle ElevenLabs (<https://elevenlabs.io/docs/help-center/product/core-capabilities/text-to-speech/whats-the-maximum-amount-of-characters-and-text-i-can-generate>) :
  - **Eleven v4** (`eleven_v4`) : 100 000 caractères (~100 min)
  - **Eleven v3** (`eleven_v3`) : 5 000 caractères (~5 min)
  - **Flash v2.5** (`eleven_flash_v2_5`) : 40 000 caractères (~40 min)
  - **Turbo v2.5** (`eleven_turbo_v2_5`) : 40 000 caractères (~40 min)
  - **Flash v2** (`eleven_flash_v2`) : 30 000 caractères (~30 min)
  - **Turbo v2** (`eleven_turbo_v2`) : 30 000 caractères (~30 min)
  - **Multilingual v2** (`eleven_multilingual_v2`) : 10 000 caractères (~10 min)
  - Définir un comportement explicite si `ELEVENLABS_MODEL` n'est pas dans la table connue (erreur explicite ou limite prudente par défaut + avertissement).
- Compter la longueur en **caractères Unicode** (`str::chars().count()`, pas en octets UTF-8) en incluant le séparateur `\n` ajouté à la fin de chaque phrase.
- Similairement à Acapela : si l'ajout d'une phrase fait dépasser le quota du modèle choisi, cette phrase est reportée au lot suivant.
- Gérer explicitement le cas limite d'une **phrase unique dépassant le quota du modèle** (erreur explicite plutôt qu'une boucle infinie ou un rejet tardif de l'API).
- Évaluer dans le plan l'intérêt d'un plafond pratique de sécurité (pour éviter les timeouts HTTP sur de très longs appels) et la possibilité d'utiliser `previous_text` / `next_text` pour la continuité prosodique entre batches (sans polluer `alignment`).

### 4.4. Synthèse par batch, timestamps et fusion PCM → MP3

Pour chaque batch :
1. Construire le texte à envoyer en terminant chaque phrase par le marqueur **`\n`**.
2. Appeler l'endpoint ElevenLabs `/with-timestamps` en demandant le format audio **`pcm_22050`** (PCM 16-bit mono 22 050 Hz, identique au PCM interne d'Acapela).
3. Décoder le buffer audio (`audio_base64` → `Vec<u8>` de PCM brut).
4. Extraire les timestamps de fin de chaque phrase depuis l'objet **`alignment`** (et non `normalized_alignment`, afin de retrouver exactement les caractères `\n` du texte envoyé) :
   - Localiser chaque `\n` dans `alignment.characters` et récupérer son temps de fin (`character_end_times_seconds`), ou gérer proprement la fin de la dernière phrase si le `\n` final est omis par l'API.
   - Convertir chaque temps en secondes `t_sec` en offset d'octets dans le buffer PCM du batch (aligné sur une frontière d'échantillon 16-bit = multiple de 2 octets, borné à `batch_pcm.len()`) :
     `sample_idx = (t_sec * 22050.0).round() as usize`, `byte_pos = (sample_idx * 2).min(batch_pcm.len())`.
   - Gérer les cas dégradés (nombre de `\n` retournés différent du nombre attendu, `alignment` absent) avec avertissement clair ou repli déterministe.

Fusion en fin de job (tous les batches d'un lot DTBook ou d'un fichier texte/JSON) :
1. **Concaténer** les buffers PCM de tous les batches dans l'ordre.
2. **Recaler les timestamps** de chaque batch en ajoutant la **taille réelle en octets des buffers PCM des batches précédents** (et non la somme des derniers timestamps caractères, afin d'éviter toute dérive cumulée due aux silences de fin de batch).
3. **Encoder** le PCM concaténé en MP3 CBR mono 22 050 Hz avec LAME (via le module MP3 de `tts-core`, avec fichier temporaire `/dev/shm` si disponible ou dossier temporaire du système puis déplacement/copie vers la cible finale).
4. Retourner un **`AudioFile`** (identique à Acapela : `result_file`, `duration = pcm_duration_ms(bytesize)`, `bytesize`, `audio_data`, `sentences`), de sorte que `audio_files_to_json_with_ids` et `lot_to_smil` fonctionnent sans modification de leur format de sortie.

### 4.5. Robustesse réseau et gestion des erreurs API

Contrairement au serveur Acapela local, ElevenLabs est un service HTTP distant appelé en boucle sur de nombreux lots :
- Gérer proprement les erreurs courantes avec des messages explicites : `401` (clé API invalide), `403` (notamment si le forfait du compte n'autorise pas le format `pcm_22050`), `429` (rate limit), `5xx` et timeouts réseau.
- Prévoir une politique de retry avec backoff exponentiel sur les erreurs transitoires (`429` / `5xx` / timeout).
- Afficher une progression lisible sur stdout (lot courant, batch courant, nombre de phrases, durée), cohérente avec les logs existants d'Acapela.

---

## 5. Spécification de la CLI `crates/synthesize`

### 5.1. Syntaxe attendue

```text
synthesize help
synthesize --elevenlabs voice
synthesize --elevenlabs [--smil] <dtbook.xml|sentences.txt|sentences.json> <output-directory>
synthesize [--smil] <dtbook.xml|sentences.txt|sentences.json> <output-directory>
```

Précisions :
- `help` (et idéalement `--help` / `-h`) affiche l'usage, les options disponibles et le rappel des variables `.env` pour ElevenLabs, puis quitte avec le code `0`.
- `--elevenlabs` doit être reconnu en **première position**.
- Après `--elevenlabs`, si l'argument suivant est `voice`, le programme appelle la crate `elevenlabs` pour lister les voix disponibles au format exact :
  ```text
  - Voice Name (voice language code) : VoiceID
  ```
- Sinon, le programme exécute la pipeline de synthèse via `elevenlabs` (en acceptant `--smil` en option, dans n'importe quelle position après `--elevenlabs`, comme pour Acapela).
- Sans `--elevenlabs`, le comportement historique Acapela est intégralement préservé sous Linux.
- **Comportement multiplateforme de la CLI** : supprimer le stub global `#[cfg(not(target_os = "linux"))]` qui bloquait toute la CLI hors Linux. Sur Windows/macOS, `help` et `--elevenlabs ...` s'exécutent normalement ; seul le lancement du moteur Acapela (sans `--elevenlabs`) retourne un message d'erreur explicite indiquant que `libnscube` est requis sous Linux.

### 5.2. Résumé du flux de synthèse et fichiers produits

Pour tout moteur (Acapela ou ElevenLabs) :
1. Lecture du fichier d'entrée (texte brut UTF-8, JSON `{ "id": "phrase" }` ou DTBook XML) et construction des jobs (`build_synthesis_jobs` ou `parse_dtbook_lots_detailed` si DTBook + `--smil`).
2. Préparation des phrases, découpage en batches, synthèse avec récupération des timestamps, concaténation PCM, resynchronisation des timestamps et encodage MP3 LAME.
3. Écriture dans `<output-directory>` des fichiers de sortie en conservant exactement le nommage existant (`lot_output_stem` pour DTBook : `<stem>_XXX` sur 3 chiffres) :

**Exemple 1 — DTBook XML avec `--smil` :**
```sh
synthesize --elevenlabs --smil input-dtbook.xml output-directory/
```
Produit :
```text
output-directory/input-dtbook_001.smil
output-directory/input-dtbook_001.mp3
output-directory/input-dtbook_002.smil
output-directory/input-dtbook_002.mp3
...
```
*(Les fichiers SMIL 1.0 conservent exactement la structure générée par `lot_to_smil` : `par_heading`, `par_N` synchronisés sur les `<sent id="...">`, et `par_page_N` sur les `<pagenum id="...">`.)*

**Exemple 2 — Texte brut (ou JSON) :**
```sh
synthesize --elevenlabs input-text.txt output-directory/
```
Produit :
```text
output-directory/input-text.json
output-directory/input-text.mp3
```
*(Pour un texte brut ou un JSON, `--smil` reste ignoré et `.json` est produit, comme avec Acapela.)*

---

## 6. Stratégie de tests attendue

Conformément à la philosophie du projet (`AGENTS.md`), toute la logique pure doit être testable **hors-ligne, sans clé API et sur Windows comme sur Linux** :

1. **Tests unitaires (exécutés par `cargo test --workspace`)** :
   - Parsing CLI : `help`, `--elevenlabs voice`, `--elevenlabs --smil ...`, compatibilité Acapela, options inconnues, arguments manquants.
   - Chargement et validation de la configuration (`ELEVENLABS_KEY`, `ELEVENLABS_MODEL`, `ELEVENLABS_VOICE`), y compris mode `voice` sans modèle/voix.
   - Mapping modèle → quota de caractères (tous les modèles listés + cas inconnu).
   - Nettoyage de texte (`*`, espaces, `\n`/`\r` internes, phrases devenant vides).
   - Batching par limite de caractères Unicode (caractères accentués français, comptage du `\n`, bascule au batch suivant, phrase unique > limite).
   - Extraction des `SentenceMark` à partir de réponses `alignment` simulées : cas nominal, phrases vides préservées au bon offset, gestion d'un `\n` final absent ou manquant, fusion multi-batches basée sur la taille réelle des PCM sans dérive temporelle.
   - Test de bout en bout hors-ligne : DTBook XML réel (avec `doctitle`, `h1`…`h6`, `<sent id="...">`, `<pagenum id="...">`, phrase vide après nettoyage) → lots → `AudioFile` simulé → `lot_to_smil` et `audio_files_to_json_with_ids` validant le XML SMIL 1.0 et la cohérence des timestamps.
   - Test unitaire d'encodage MP3 LAME multiplateforme (encodage d'un court signal PCM 22 050 Hz mono → vérification de la création d'un fichier MP3 valide/non vide).
   - Non-régression complète sur tous les tests existants de `acapela` et `synthesize`.

2. **Tests d'intégration (`#[ignore]`, nécessitant `.env` valide + réseau)** :
   - Listage des voix via l'API réelle.
   - Synthèse d'un court échantillon multi-phrases en `pcm_22050` avec timestamps, vérification du décodage PCM, de la présence des `\n` dans `alignment` et de la production d'un couple `.mp3` + `.smil`.

---

## 7. Livrable attendu de l'agent IA

Avant d'écrire ou modifier du code applicatif, tu dois :

1. **Auditer le dépôt** (`AGENTS.md`, `Cargo.toml`, `crates/acapela`, `crates/lame-sys`, `crates/synthesize`, `elevenlabs/`) ainsi que l'API réelle de `elevenlabs-rust-sdk = "1.0.0"` déjà résolue dans `Cargo.lock`.
2. **Produire un plan de développement détaillé et ordonné par phases** couvrant :
   - Le découpage exact de `crates/tts-core`, `crates/acapela`, `crates/elevenlabs` et `crates/synthesize` (modules, dépendances, ré-exports et impact sur `AGENTS.md` / `README.md`).
   - Le choix technique retenu pour l'encodage MP3 LAME multiplateforme (Windows + Linux) et ses prérequis de compilation.
   - La vérification de compatibilité de `elevenlabs-rust-sdk = "1.0.0"` avec `/with-timestamps`, `pcm_22050` et le listage des voix (et la solution proposée si le SDK présente un manque).
   - La conception précise du pipeline `nettoyage -> batching -> appel API -> alignement -> fusion PCM/timestamps -> MP3 -> JSON/SMIL` (en détaillant le traitement des phrases vides et des cas limites).
   - Le plan de tests unitaires et d'intégration, ainsi que les commandes de validation à exécuter sur Windows et Linux.
   - Les éventuels risques ou questions ouvertes à trancher avant implémentation.
