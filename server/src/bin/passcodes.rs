//! 参加者IDごとの合言葉を作る（実験担当者用）。
//!
//! 使い方（server フォルダで）:
//!   cargo run --release --bin passcodes -- P01..P20
//!   cargo run --release --bin passcodes -- P21 P22
//!
//! `logs/passcodes.csv`（LOG_DIR があればそこ）に追記し、作った合言葉を一覧で表示する。
//! すでに合言葉があるIDはそのまま（作り直したいときは、そのIDの行を消してからもう一度実行する）。
//! サーバの起動し直しは要らない（ログインのたびに読み直す）。

use server::services::passcodes::{expand_ids, generate_passcode, parse_passcodes, passcodes_path, CSV_HEADER};
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("使い方: cargo run --release --bin passcodes -- P01..P20 [P21 ...]");
        std::process::exit(2);
    }
    let mut ids = Vec::new();
    for a in &args {
        match expand_ids(a) {
            Some(list) => ids.extend(list),
            None => {
                eprintln!("IDの書き方が正しくありません: {}（例: P01..P20 または P05）", a);
                std::process::exit(2);
            }
        }
    }

    let path = passcodes_path();
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let existing = parse_passcodes(&text);

    let mut new_lines = String::new();
    let mut rows = Vec::new();
    for id in ids {
        if let Some(code) = existing.get(&id) {
            rows.push((id, code.clone(), "作成済み"));
        } else if !rows.iter().any(|(r, _, _)| r == &id) {
            let code = generate_passcode();
            new_lines.push_str(&format!("{},{}\r\n", id, code));
            rows.push((id, code, "新規"));
        }
    }

    if !new_lines.is_empty() {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).expect("フォルダを作れません");
        }
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(&path).expect("passcodes.csv を開けません");
        if text.is_empty() {
            file.write_all("\u{feff}".as_bytes()).unwrap();
            file.write_all(format!("{}\r\n", CSV_HEADER).as_bytes()).unwrap();
        } else if !text.ends_with('\n') {
            file.write_all(b"\r\n").unwrap();
        }
        file.write_all(new_lines.as_bytes()).expect("passcodes.csv に書けません");
    }

    println!("参加者ID\t合言葉\t");
    for (id, code, note) in &rows {
        println!("{}\t{}\t{}", id, code, note);
    }
    println!("保存先: {}", path.display());
}
