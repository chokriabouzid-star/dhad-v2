//! `verify/k1b-corpus-diff.tsv`: ‏12,472 تيّارًا (6,236 آية × طبعتين).
//! يتحقق من التيارات ويقارن CoreHash ثم PhoneticHash دون تعديل الملف.

mod verify_common;

use dhad_v2::hash::{core_hash_v2, phonetic_hash_v2, to_hex};
use dhad_v2::validate_stream;
use verify_common::{parse_atoms_hex, read_verify};

const EXPECTED_STREAMS: usize = 12_472;

fn run(check_phonetic: bool) {
    let text = read_verify("k1b-corpus-diff.tsv");
    let rows: Vec<&str> = text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .collect();
    assert_eq!(rows.len(), EXPECTED_STREAMS, "corpus row count");

    let mut failures: Vec<String> = Vec::new();
    let mut checked = 0usize;
    for line in rows {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 6, "bad corpus row");
        let (edition, reference) = (f[0], f[1]);
        let n: usize = f[2].parse().expect("n_atoms");
        let atoms = parse_atoms_hex(f[5]);
        if atoms.len() != n {
            failures.push(format!(
                "{edition} {reference}: atom count {} != {n}",
                atoms.len()
            ));
        } else if let Err(e) = validate_stream(&atoms) {
            failures.push(format!("{edition} {reference}: rejected {e}"));
        } else {
            match core_hash_v2(&atoms) {
                Ok(core) if to_hex(&core) == f[3] => {}
                Ok(core) => failures.push(format!(
                    "{edition} {reference}: core {} != {}",
                    to_hex(&core),
                    f[3]
                )),
                Err(e) => failures.push(format!("{edition} {reference}: core rejected {e}")),
            }
            if check_phonetic {
                match phonetic_hash_v2(&atoms) {
                    Ok(ph) if to_hex(&ph) == f[4] => {}
                    Ok(ph) => failures.push(format!(
                        "{edition} {reference}: phonetic {} != {}",
                        to_hex(&ph),
                        f[4]
                    )),
                    Err(e) => {
                        failures.push(format!("{edition} {reference}: phonetic rejected {e}"));
                    }
                }
            }
        }
        checked += 1;
        if failures.len() >= 5 {
            break;
        }
    }

    for failure in &failures {
        eprintln!("FAIL {failure}");
    }
    assert!(
        failures.is_empty(),
        "{} failure(s); first {} shown",
        failures.len(),
        failures.len().min(5)
    );
    assert_eq!(checked, EXPECTED_STREAMS);
    println!(
        "K1B_CORPUS {} {checked}/{EXPECTED_STREAMS}",
        if check_phonetic {
            "core+phonetic"
        } else {
            "core"
        }
    );
}

#[test]
fn corpus_core_hash_12472_of_12472() {
    run(false);
}

#[test]
fn corpus_both_hashes_12472_of_12472() {
    run(true);
}
