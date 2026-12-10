//! Integration tests requiring a live Acapela TTS server on 127.0.0.1:6666.
//!
//! Run explicitly with:
//! `cargo test -p acapela --test linux_server -- --ignored`
//!
//! (Port of the checks in acapela/test.cpp, minus its hardcoded local paths.)

#![cfg(target_os = "linux")]

use acapela::{speak, synthesize, AcapelaConnection};

#[test]
#[ignore = "requires a running Acapela TTS server on 127.0.0.1:6666"]
fn connect_list_voices_and_speak() {
    let conn = AcapelaConnection::connect(None).expect("connect");
    let voices = conn.get_voices().expect("get_voices");
    assert!(!voices.is_empty(), "no voices found on the server");

    let voice = conn
        .find_voice_by_name("manon22k")
        .expect("select voice");

    let result = speak(
        &conn,
        "Bienvenue dans le moteur \\mrk=2\\ de synthese \\mrk=1\\ Acapela.",
        &voice,
    )
    .expect("speak");
    assert!(!result.audio_data.is_empty(), "no audio produced");
    assert_eq!(
        result.bookmark_positions.len(),
        result.bookmark_names.len()
    );

    conn_drop_is_safe(conn);
}

fn conn_drop_is_safe(conn: AcapelaConnection) {
    drop(conn); // RAII disconnect — port of the explicit disconnect() call
}

#[test]
#[ignore = "requires a running Acapela TTS server on 127.0.0.1:6666"]
fn synthesize_small_file() {
    let conn = AcapelaConnection::connect(None).expect("connect");
    let voice = conn.find_voice_by_name("manon22k").expect("voice");

    let text = "Ceci est une première phrase.\nCeci est une deuxième phrase.\n";
    let out = std::env::temp_dir().join("acapela_rust_it_test.mp3");
    let result = synthesize(&conn, text, &voice, "\n", &out).expect("synthesize");

    assert!(out.exists());
    assert!(result.bytesize > 0);
    assert_eq!(result.sentences.len(), 2, "expected 2 sentence end marks");
    // Mark positions must be non-decreasing within the audio stream.
    let positions: Vec<usize> = result.sentences.iter().map(|m| m.pos).collect();
    let mut sorted = positions.clone();
    sorted.sort_unstable();
    assert_eq!(positions, sorted, "sentence positions must be ordered");

    std::fs::remove_file(&out).ok();
}
