//! Showcase native GPUI Nyawit: katalog 49 komponen + editor kode
//! dalam satu jendela, tema Hutan Malam/Siang.
//!
//! Jalankan jendela showcase: `cargo run -p nyawit-showcase`
//! Cetak contoh kode komponen: `cargo run -p nyawit-showcase -- --contoh Button`

use nyawit_editor_gpui::component_examples::{code_example_for, COMPONENT_EXAMPLES};

fn print_help() {
    println!("nyawit-showcase — showcase GPUI 49 komponen & contoh kode Rust");
    println!();
    println!("Penggunaan:");
    println!("  cargo run -p nyawit-showcase                    Buka jendela GUI showcase");
    println!("  cargo run -p nyawit-showcase -- --list          Daftar seluruh 49 komponen");
    println!("  cargo run -p nyawit-showcase -- --contoh <Nama> Cetak contoh kode Rust komponen");
}

fn main() {
    let mut args = std::env::args().skip(1);
    if let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return;
            }
            "--list" => {
                for (index, (name, _)) in COMPONENT_EXAMPLES.iter().enumerate() {
                    println!("{:>2}. {name}", index + 1);
                }
                return;
            }
            "--contoh" | "--kode" => {
                let Some(name) = args.next() else {
                    eprintln!("Error: sebutkan nama komponen setelah {arg}, mis. --contoh Button");
                    std::process::exit(1);
                };
                match code_example_for(&name) {
                    Some(code) => {
                        println!("// Contoh kode: {name}\n\n{code}");
                    }
                    None => {
                        eprintln!(
                            "Komponen `{name}` tidak ditemukan. Jalankan `--list` untuk daftar lengkap."
                        );
                        std::process::exit(1);
                    }
                }
                return;
            }
            other => {
                eprintln!("Argumen tidak dikenal: {other}");
                print_help();
                std::process::exit(1);
            }
        }
    }

    nyawit_editor_gpui::run_showcase();
}
