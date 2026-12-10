//! Live integration tests against the ElevenLabs API.
//!
//! Requires a `.env` file (or environment variables) containing:
//! - `ELEVENLABS_KEY`
//! - `ELEVENLABS_MODEL`
//! - `ELEVENLABS_VOICE`
//!
//! Run explicitly with:
//! `cargo test -p elevenlabs --test live_api -- --ignored --nocapture`

use elevenlabs::{
    list_voices, load_dotenv, synthesize, ElevenLabsConfig, ElevenLabsVoiceConfig,
};

#[tokio::test]
#[ignore = "requiert un fichier .env valide et un accès réseau à l'API ElevenLabs"]
async fn list_voices_returns_account_voices() {
    load_dotenv();
    let cfg = ElevenLabsVoiceConfig::from_env().expect("ELEVENLABS_KEY manquant");
    let voices = list_voices(&cfg.api_key).await.expect("list_voices");
    assert!(!voices.is_empty(), "aucune voix retournée par ElevenLabs");
    for v in voices.iter().take(5) {
        println!("- {} ({}) : {}", v.name, v.language, v.id);
    }
}

#[tokio::test]
#[ignore = "requiert un fichier .env valide (forfait pcm_22050) et un accès réseau à ElevenLabs"]
async fn synthesize_two_sentences_with_timestamps() {
    load_dotenv();
    let cfg = ElevenLabsConfig::from_env().expect("configuration .env ElevenLabs invalide");

    let text = "Ceci est une première phrase.\nCeci est une deuxième phrase.";
    let out = std::env::temp_dir().join("elevenlabs_live_it_test.mp3");
    let result = synthesize(&cfg, text, "\n", &out)
        .await
        .expect("synthesize");

    assert!(out.exists());
    assert!(result.bytesize > 0);
    assert!(result.duration > 0);
    assert_eq!(result.sentences.len(), 2);
    assert!(result.sentences[0].pos <= result.sentences[1].pos);

    let _ = std::fs::remove_file(&out);
}
