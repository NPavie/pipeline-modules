//! Multi-engine TTS CLI (`acapela` on Linux, `elevenlabs` on Windows & Linux).
//!
//! Usage:
//! - `synthesize help`
//! - `synthesize --elevenlabs voice`
//! - `synthesize --elevenlabs [--smil] [--for-html] <sentence-file> <output-dir>`
//! - `synthesize [--smil] [--for-html] <sentence-file> <output-dir>` (Acapela, Linux only)
//!
//! Reads a UTF-8 sentence file — plain text (one sentence per line), a JSON
//! object `{ "id": "sentence", ... }`, or a DTBook XML file (`<sent id="…">`) —
//! and writes `<output-dir>/<stem>.mp3` plus `<output-dir>/<stem>.json`
//! (or `<output-dir>/<stem>_XXX.mp3` + `<output-dir>/<stem>_XXX.json` for
//! DTBook lots without `--smil`).
//!
//! With `--smil` on a DTBook XML input, produces a DAISY 2.02 file set in
//! `<output-dir>`: the source DTBook XML copy, `{XXX}-{title}.mp3` +
//! `{XXX}-{title}.smil` per lot, `master.smil`, and `ncc.html`. Passing
//! `--for-html` replaces the `.xml` extension with `.html` in SMIL `<text src>`
//! references.

use std::env;
use std::env::current_dir;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

use tts_core::{
    audio_files_to_json_with_ids, build_master_smil, build_ncc_html, build_synthesis_jobs,
    looks_like_xml, lot_to_smil_with_elapsed, parse_dtbook_document, smil_lot_output_stem,
    AudioFile, DtbookLot, DtbookMetadata, MasterSmilEntry, NccLotEntry, SentenceInput,
};

/// Sentence separator: one sentence per line.
const SENTENCE_SEPARATOR: &str = "\n";

#[derive(Debug, PartialEq, Eq)]
enum CliCommand {
    Help,
    AcapelaSynthesize {
        input_file: PathBuf,
        output_dir: PathBuf,
        smil: bool,
        for_html: bool,
    },
    ElevenLabsVoices,
    ElevenLabsSynthesize {
        input_file: PathBuf,
        output_dir: PathBuf,
        smil: bool,
        for_html: bool,
    },
}

fn usage_text() -> &'static str {
    concat!(
        "Usage :\n",
        "  synthesize help\n",
        "  synthesize --elevenlabs voice\n",
        "  synthesize --elevenlabs [--smil] [--for-html] <fichier-entree> <repertoire-sortie>\n",
        "  synthesize [--smil] [--for-html] <fichier-entree> <repertoire-sortie>   (moteur Acapela, Linux uniquement)\n",
        "\n",
        "Formats d'entrée acceptés :\n",
        "  - Texte brut UTF-8 (une phrase par ligne)\n",
        "  - JSON { \"id\": \"phrase\", ... }\n",
        "  - DTBook XML (<sent id=\"…\">), découpé en lots <nom>_001, <nom>_002, ... (ou {XXX}-{titre} avec --smil)\n",
        "\n",
        "Options :\n",
        "  --elevenlabs   Utilise le moteur ElevenLabs (en première position)\n",
        "  voice          Après --elevenlabs : liste les voix disponibles pour le compte\n",
        "  --smil         Pour un DTBook XML, génère un jeu DAISY 2.02 ({XXX}-{titre}.mp3/.smil, master.smil, ncc.html)\n",
        "  --for-html     Avec --smil : remplace l'extension .xml par .html dans les attributs text/@src des SMIL\n",
        "  help, --help   Affiche cette aide\n",
        "\n",
        "Configuration ElevenLabs (.env ou variables d'environnement) :\n",
        "  ELEVENLABS_KEY=<cle_api>            (requis pour voice et synthèse)\n",
        "  ELEVENLABS_MODEL=eleven_flash_v2_5  (requis pour la synthèse)\n",
        "  ELEVENLABS_VOICE=<voice_id>         (requis pour la synthèse)\n",
    )
}

fn parse_synthesis_args(args: &[String]) -> Result<(PathBuf, PathBuf, bool, bool), String> {
    let mut smil = false;
    let mut for_html = false;
    let mut after_double_dash = false;
    let mut positional: Vec<&str> = Vec::new();

    for arg in args {
        if !after_double_dash && arg == "--" {
            after_double_dash = true;
        } else if !after_double_dash && arg == "--smil" {
            smil = true;
        } else if !after_double_dash && arg == "--for-html" {
            for_html = true;
        } else if !after_double_dash && arg.starts_with('-') {
            return Err(format!("option inconnue : {}", arg));
        } else {
            positional.push(arg.as_str());
        }
    }

    if positional.len() < 2 {
        return Err(
            "besoin d'un fichier de phrases utf8 (1 par ligne), d'un fichier json { \"id\": \"phrase\" }, d'un fichier DTBook xml (<sent id=\"…\">) et d'un répertoire de sortie (options : --smil, --for-html)"
                .to_string(),
        );
    }

    Ok((
        PathBuf::from(positional[0]),
        PathBuf::from(positional[1]),
        smil,
        for_html,
    ))
}

fn parse_cli_args(args: &[String]) -> Result<CliCommand, String> {
    let rest = if args.len() > 1 { &args[1..] } else { &[] };

    if let Some(first) = rest.first() {
        if first == "help" || first == "--help" || first == "-h" {
            return Ok(CliCommand::Help);
        }

        if first == "--elevenlabs" {
            let sub = &rest[1..];
            if let Some(second) = sub.first() {
                if second == "help" || second == "--help" || second == "-h" {
                    return Ok(CliCommand::Help);
                }
                if second == "voice" {
                    if sub.len() > 1 {
                        return Err(format!(
                            "argument inattendu après \"--elevenlabs voice\" : {}",
                            sub[1]
                        ));
                    }
                    return Ok(CliCommand::ElevenLabsVoices);
                }
            }
            let (input_file, output_dir, smil, for_html) = parse_synthesis_args(sub)?;
            return Ok(CliCommand::ElevenLabsSynthesize {
                input_file,
                output_dir,
                smil,
                for_html,
            });
        }
    }

    let (input_file, output_dir, smil, for_html) = parse_synthesis_args(rest)?;
    Ok(CliCommand::AcapelaSynthesize {
        input_file,
        output_dir,
        smil,
        for_html,
    })
}

/// Compute the filename referenced in SMIL `<text src="…#id" />` attributes:
/// keeps `dtbook_filename` unchanged by default, or replaces its extension
/// with `.html` when `--for-html` is passed.
fn smil_text_filename(dtbook_filename: &str, for_html: bool) -> String {
    if for_html {
        Path::new(dtbook_filename)
            .with_extension("html")
            .to_string_lossy()
            .into_owned()
    } else {
        dtbook_filename.to_string()
    }
}

enum JobOutput {
    Json(SentenceInput),
    Smil(DtbookLot),
}

impl JobOutput {
    fn input(&self) -> &SentenceInput {
        match self {
            JobOutput::Json(input) => input,
            JobOutput::Smil(lot) => &lot.input,
        }
    }
}

struct PreparedJobs {
    output_dir: PathBuf,
    smil_text_filename: String,
    dtbook_metadata: Option<DtbookMetadata>,
    jobs: Vec<(String, JobOutput)>,
}

struct CompletedSmilLot {
    lot_number: usize,
    smil_filename: String,
    entry_par_id: Option<String>,
}

fn copy_dtbook_to_output(input_file: &Path, output_dir: &Path, dtbook_filename: &str) {
    let dest = output_dir.join(dtbook_filename);
    if let (Ok(src_canon), Ok(dest_canon)) = (input_file.canonicalize(), dest.canonicalize()) {
        if src_canon == dest_canon {
            return;
        }
    }
    if let Err(err) = fs::copy(input_file, &dest) {
        eprintln!(
            "Impossible de copier {} vers {} : {}",
            input_file.display(),
            dest.display(),
            err
        );
        exit(3);
    }
}

fn write_text_file(path: &Path, content: &str) {
    if path.exists() {
        fs::remove_file(path).unwrap_or_else(|err| {
            eprintln!("Impossible de supprimer {} : {}", path.display(), err);
            exit(2);
        });
    }
    if let Err(err) = fs::write(path, content) {
        eprintln!("Impossible d'écrire {} : {}", path.display(), err);
        exit(3);
    }
}

fn prepare_jobs(
    input_file: &Path,
    raw_output_dir: &Path,
    smil: bool,
    for_html: bool,
) -> PreparedJobs {
    let output_dir = if raw_output_dir.is_absolute() {
        raw_output_dir.to_path_buf()
    } else {
        current_dir()
            .unwrap_or_else(|err| {
                eprintln!("Impossible de récupérer le répertoire courant : {}", err);
                exit(2);
            })
            .join(raw_output_dir)
    };

    fs::create_dir_all(&output_dir).unwrap_or_else(|err| {
        eprintln!(
            "Impossible de créer le répertoire de sortie {} : {}",
            output_dir.display(),
            err
        );
        exit(2);
    });

    let content = match fs::read_to_string(input_file) {
        Ok(content) => content,
        Err(err) => {
            eprintln!("Impossible de lire {} : {}", input_file.display(), err);
            exit(2);
        }
    };

    let base_name = input_file
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "output".to_string());
    let dtbook_filename = input_file
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| format!("{}.xml", base_name));

    let is_dtbook = looks_like_xml(&content);
    let (dtbook_metadata, jobs): (Option<DtbookMetadata>, Vec<(String, JobOutput)>) =
        if is_dtbook && smil {
            match parse_dtbook_document(&content) {
                Ok(doc) => {
                    copy_dtbook_to_output(input_file, &output_dir, &dtbook_filename);
                    let jobs = doc
                        .lots
                        .into_iter()
                        .enumerate()
                        .map(|(index, lot)| {
                            let lot_number = index + 1;
                            if lot.heading_id.is_none() {
                                eprintln!(
                                    "Avertissement : lot {:03} (\"{}\") sans attribut id sur son titre ; lien SMIL/NCC de repli utilisé.",
                                    lot_number, lot.title_text
                                );
                            }
                            let stem = smil_lot_output_stem(lot_number, &lot.title_text);
                            (stem, JobOutput::Smil(lot))
                        })
                        .collect();
                    (Some(doc.metadata), jobs)
                }
                Err(err) => {
                    eprintln!("Impossible d'analyser {} : {}", input_file.display(), err);
                    exit(2);
                }
            }
        } else {
            match build_synthesis_jobs(&base_name, &content) {
                Ok(jobs) => (
                    None,
                    jobs.into_iter()
                        .map(|(name, input)| (name, JobOutput::Json(input)))
                        .collect(),
                ),
                Err(err) => {
                    eprintln!("Impossible d'analyser {} : {}", input_file.display(), err);
                    exit(2);
                }
            }
        };

    if is_dtbook {
        println!("{} : {} lots à synthétiser", base_name, jobs.len());
    }

    PreparedJobs {
        output_dir,
        smil_text_filename: smil_text_filename(&dtbook_filename, for_html),
        dtbook_metadata,
        jobs,
    }
}

fn write_job_metadata(
    prepared: &PreparedJobs,
    lot_index: usize,
    job_base_name: &str,
    audio_filename: &str,
    job_output: &JobOutput,
    result: AudioFile,
    running_elapsed_ms: &mut i64,
    completed_smil_lots: &mut Vec<CompletedSmilLot>,
) {
    match job_output {
        JobOutput::Smil(lot) => {
            let smil_filename = format!("{}.smil", job_base_name);
            let smil_out = lot_to_smil_with_elapsed(
                &result,
                lot,
                &prepared.smil_text_filename,
                audio_filename,
                *running_elapsed_ms,
            );
            write_text_file(&prepared.output_dir.join(&smil_filename), &smil_out.xml);
            *running_elapsed_ms += smil_out.duration_ms;
            completed_smil_lots.push(CompletedSmilLot {
                lot_number: lot_index + 1,
                smil_filename,
                entry_par_id: smil_out.entry_par_id,
            });
        }
        JobOutput::Json(input) => {
            let output_meta = prepared.output_dir.join(format!("{}.json", job_base_name));
            let serialized = audio_files_to_json_with_ids(&[result], &input.ids);
            write_text_file(&output_meta, &serialized);
        }
    }
}

fn write_daisy202_package_files(
    prepared: &PreparedJobs,
    narrator: &str,
    total_duration_ms: i64,
    completed_smil_lots: &[CompletedSmilLot],
) {
    let Some(metadata) = &prepared.dtbook_metadata else {
        return;
    };

    let mut master_entries: Vec<MasterSmilEntry> = Vec::with_capacity(completed_smil_lots.len());
    let mut ncc_entries: Vec<NccLotEntry<'_>> = Vec::with_capacity(completed_smil_lots.len());
    let mut doc_title: &str = "";

    for (completed, (_, job_output)) in completed_smil_lots.iter().zip(prepared.jobs.iter()) {
        if let JobOutput::Smil(lot) = job_output {
            if completed.lot_number == 1 {
                doc_title = &lot.title_text;
            }
            master_entries.push(MasterSmilEntry {
                lot_number: completed.lot_number,
                title_text: lot.title_text.clone(),
                smil_filename: completed.smil_filename.clone(),
                entry_par_id: completed.entry_par_id.clone(),
            });
            ncc_entries.push(NccLotEntry {
                lot_number: completed.lot_number,
                lot,
                smil_filename: completed.smil_filename.clone(),
                entry_par_id: completed.entry_par_id.clone(),
            });
        }
    }

    let master_smil = build_master_smil(doc_title, total_duration_ms, &master_entries);
    write_text_file(&prepared.output_dir.join("master.smil"), &master_smil);

    let ncc_html = build_ncc_html(metadata, doc_title, narrator, total_duration_ms, &ncc_entries);
    write_text_file(&prepared.output_dir.join("ncc.html"), &ncc_html);
}

fn build_tokio_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Runtime::new().unwrap_or_else(|err| {
        eprintln!("Impossible d'initialiser le runtime asynchrone : {}", err);
        exit(2);
    })
}

fn run_elevenlabs_voices() {
    elevenlabs::load_dotenv();
    let cfg = match elevenlabs::ElevenLabsVoiceConfig::from_env() {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("Erreur de configuration ElevenLabs : {}", err);
            exit(2);
        }
    };

    let rt = build_tokio_runtime();
    match rt.block_on(elevenlabs::list_voices(&cfg.api_key)) {
        Ok(voices) => {
            for voice in voices {
                println!("- {} ({}) : {}", voice.name, voice.language, voice.id);
            }
        }
        Err(err) => {
            eprintln!("Erreur ElevenLabs : {}", err);
            exit(1);
        }
    }
}

fn run_elevenlabs_synthesize(input_file: &Path, output_dir: &Path, smil: bool, for_html: bool) {
    // Load .env from the caller's working directory before doing anything else.
    elevenlabs::load_dotenv();
    let cfg = match elevenlabs::ElevenLabsConfig::from_env() {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("Erreur de configuration ElevenLabs : {}", err);
            exit(2);
        }
    };

    let prepared = prepare_jobs(input_file, output_dir, smil, for_html);
    let rt = build_tokio_runtime();

    let narrator = if prepared.dtbook_metadata.is_some() {
        let voice_name = match rt.block_on(elevenlabs::get_voice_name(&cfg.api_key, &cfg.voice_id))
        {
            Ok(name) => name,
            Err(err) => {
                eprintln!(
                    "Avertissement : impossible de récupérer le nom de la voix ElevenLabs ({}), utilisation de l'identifiant \"{}\".",
                    err, cfg.voice_id
                );
                cfg.voice_id.clone()
            }
        };
        elevenlabs::narrator_label(&voice_name)
    } else {
        String::new()
    };

    let mut running_elapsed_ms: i64 = 0;
    let mut completed_smil_lots: Vec<CompletedSmilLot> = Vec::new();

    for (index, (job_base_name, job_output)) in prepared.jobs.iter().enumerate() {
        let audio_filename = format!("{}.mp3", job_base_name);
        let output_mp3 = prepared.output_dir.join(&audio_filename);

        match rt.block_on(elevenlabs::synthesize(
            &cfg,
            &job_output.input().content,
            SENTENCE_SEPARATOR,
            &output_mp3,
        )) {
            Ok(result) => {
                write_job_metadata(
                    &prepared,
                    index,
                    job_base_name,
                    &audio_filename,
                    job_output,
                    result,
                    &mut running_elapsed_ms,
                    &mut completed_smil_lots,
                );
            }
            Err(err) => {
                eprintln!("Erreur ElevenLabs : {}", err);
                exit(1);
            }
        }
    }

    write_daisy202_package_files(&prepared, &narrator, running_elapsed_ms, &completed_smil_lots);
}

#[cfg(target_os = "linux")]
fn run_acapela_synthesize(input_file: &Path, output_dir: &Path, smil: bool, for_html: bool) {
    use acapela::{synthesize, AcapelaConnection};

    /// Voice used by the original C++ binary (hardcoded there too).
    const VOICE_NAME: &str = "manon22k";

    let prepared = prepare_jobs(input_file, output_dir, smil, for_html);

    // Like the C++: chdir to the executable's directory so a lexicon.dic
    // placed next to the binary is found, and relative paths resolve from
    // there.
    let exe_dir = env::current_exe()
        .ok()
        .and_then(|p| p.canonicalize().ok())
        .and_then(|p| p.parent().map(Path::to_path_buf));
    if let Some(dir) = &exe_dir {
        let _ = env::set_current_dir(dir);
    }
    let lexicon: Option<PathBuf> = exe_dir
        .as_ref()
        .map(|dir| dir.join("lexicon.dic"))
        .filter(|p| p.exists());

    let conn = match AcapelaConnection::connect(lexicon.as_deref()) {
        Ok(conn) => conn,
        Err(err) => {
            eprintln!("{}", err.message);
            exit(2);
        }
    };

    let voice = match conn.find_voice_by_name(VOICE_NAME) {
        Ok(voice) => voice,
        Err(err) => {
            eprintln!("{}", err.message);
            exit(2);
        }
    };

    let narrator = voice.narrator_label();
    let mut running_elapsed_ms: i64 = 0;
    let mut completed_smil_lots: Vec<CompletedSmilLot> = Vec::new();

    for (index, (job_base_name, job_output)) in prepared.jobs.iter().enumerate() {
        let audio_filename = format!("{}.mp3", job_base_name);
        let output_mp3 = prepared.output_dir.join(&audio_filename);

        match synthesize(
            &conn,
            &job_output.input().content,
            &voice,
            SENTENCE_SEPARATOR,
            &output_mp3,
        ) {
            Ok(result) => {
                write_job_metadata(
                    &prepared,
                    index,
                    job_base_name,
                    &audio_filename,
                    job_output,
                    result,
                    &mut running_elapsed_ms,
                    &mut completed_smil_lots,
                );
            }
            Err(err) => {
                eprintln!("Erreur - {} : {}", err.code, err.message);
                exit(1);
            }
        }
    }

    write_daisy202_package_files(&prepared, &narrator, running_elapsed_ms, &completed_smil_lots);
}

#[cfg(not(target_os = "linux"))]
fn run_acapela_synthesize(_input_file: &Path, _output_dir: &Path, _smil: bool, _for_html: bool) {
    eprintln!(
        "Le moteur Acapela (mode par défaut) nécessite Linux et la bibliothèque client nscube. \
         Utilisez --elevenlabs (ou `synthesize help`) sur cette plateforme."
    );
    exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let command = match parse_cli_args(&args) {
        Ok(cmd) => cmd,
        Err(err) => {
            eprintln!("{}", err);
            exit(1);
        }
    };

    match command {
        CliCommand::Help => {
            print!("{}", usage_text());
        }
        CliCommand::ElevenLabsVoices => {
            run_elevenlabs_voices();
        }
        CliCommand::ElevenLabsSynthesize {
            input_file,
            output_dir,
            smil,
            for_html,
        } => {
            run_elevenlabs_synthesize(&input_file, &output_dir, smil, for_html);
        }
        CliCommand::AcapelaSynthesize {
            input_file,
            output_dir,
            smil,
            for_html,
        } => {
            run_acapela_synthesize(&input_file, &output_dir, smil, for_html);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_string()).collect()
    }

    #[test]
    fn parses_help_variants() {
        for argv in [
            &["synthesize", "help"][..],
            &["synthesize", "--help"][..],
            &["synthesize", "-h"][..],
            &["synthesize", "--elevenlabs", "help"][..],
        ] {
            assert_eq!(parse_cli_args(&s(argv)).unwrap(), CliCommand::Help);
        }
    }

    #[test]
    fn parses_elevenlabs_voice_subcommand() {
        assert_eq!(
            parse_cli_args(&s(&["synthesize", "--elevenlabs", "voice"])).unwrap(),
            CliCommand::ElevenLabsVoices
        );
        let err = parse_cli_args(&s(&["synthesize", "--elevenlabs", "voice", "extra"])).unwrap_err();
        assert!(err.contains("inattendu"), "{}", err);
    }

    #[test]
    fn parses_elevenlabs_synthesize_with_and_without_smil_and_for_html() {
        assert_eq!(
            parse_cli_args(&s(&["synthesize", "--elevenlabs", "text.txt", "out"])).unwrap(),
            CliCommand::ElevenLabsSynthesize {
                input_file: PathBuf::from("text.txt"),
                output_dir: PathBuf::from("out"),
                smil: false,
                for_html: false,
            }
        );

        for argv in [
            &["synthesize", "--elevenlabs", "--smil", "book.xml", "out"][..],
            &["synthesize", "--elevenlabs", "book.xml", "--smil", "out"][..],
            &["synthesize", "--elevenlabs", "book.xml", "out", "--smil"][..],
        ] {
            assert_eq!(
                parse_cli_args(&s(argv)).unwrap(),
                CliCommand::ElevenLabsSynthesize {
                    input_file: PathBuf::from("book.xml"),
                    output_dir: PathBuf::from("out"),
                    smil: true,
                    for_html: false,
                }
            );
        }

        for argv in [
            &["synthesize", "--elevenlabs", "--smil", "--for-html", "book.xml", "out"][..],
            &["synthesize", "--elevenlabs", "--for-html", "book.xml", "--smil", "out"][..],
            &["synthesize", "--elevenlabs", "book.xml", "out", "--smil", "--for-html"][..],
        ] {
            assert_eq!(
                parse_cli_args(&s(argv)).unwrap(),
                CliCommand::ElevenLabsSynthesize {
                    input_file: PathBuf::from("book.xml"),
                    output_dir: PathBuf::from("out"),
                    smil: true,
                    for_html: true,
                }
            );
        }
    }

    #[test]
    fn parses_positional_args_without_smil() {
        let cli = parse_cli_args(&s(&["synthesize", "book.xml", "out"])).unwrap();
        assert_eq!(
            cli,
            CliCommand::AcapelaSynthesize {
                input_file: PathBuf::from("book.xml"),
                output_dir: PathBuf::from("out"),
                smil: false,
                for_html: false,
            }
        );
    }

    #[test]
    fn parses_smil_and_for_html_flags_in_any_position() {
        for argv in [
            &["synthesize", "--smil", "book.xml", "out"][..],
            &["synthesize", "book.xml", "--smil", "out"][..],
            &["synthesize", "book.xml", "out", "--smil"][..],
        ] {
            let cli = parse_cli_args(&s(argv)).unwrap();
            assert_eq!(
                cli,
                CliCommand::AcapelaSynthesize {
                    input_file: PathBuf::from("book.xml"),
                    output_dir: PathBuf::from("out"),
                    smil: true,
                    for_html: false,
                }
            );
        }

        for argv in [
            &["synthesize", "--smil", "--for-html", "book.xml", "out"][..],
            &["synthesize", "--for-html", "book.xml", "out", "--smil"][..],
        ] {
            let cli = parse_cli_args(&s(argv)).unwrap();
            assert_eq!(
                cli,
                CliCommand::AcapelaSynthesize {
                    input_file: PathBuf::from("book.xml"),
                    output_dir: PathBuf::from("out"),
                    smil: true,
                    for_html: true,
                }
            );
        }
    }

    #[test]
    fn smil_text_filename_replaces_xml_extension_when_for_html_enabled() {
        assert_eq!(
            smil_text_filename("dtbook-sample.xml", false),
            "dtbook-sample.xml"
        );
        assert_eq!(
            smil_text_filename("dtbook-sample.xml", true),
            "dtbook-sample.html"
        );
        assert_eq!(smil_text_filename("my.book.XML", true), "my.book.html");
        assert_eq!(smil_text_filename("book", true), "book.html");
    }

    #[test]
    fn rejects_unknown_option_and_missing_positionals() {
        let err = parse_cli_args(&s(&["synthesize", "--unknown", "a", "b"])).unwrap_err();
        assert!(err.contains("--unknown"), "{}", err);

        let err = parse_cli_args(&s(&["synthesize", "--smil", "book.xml"])).unwrap_err();
        assert!(err.contains("répertoire de sortie"), "{}", err);

        let err =
            parse_cli_args(&s(&["synthesize", "--elevenlabs", "--smil", "book.xml"])).unwrap_err();
        assert!(err.contains("répertoire de sortie"), "{}", err);

        // --elevenlabs must be in first position
        let err =
            parse_cli_args(&s(&["synthesize", "--smil", "--elevenlabs", "book.xml", "out"]))
                .unwrap_err();
        assert!(err.contains("--elevenlabs"), "{}", err);
    }
}
