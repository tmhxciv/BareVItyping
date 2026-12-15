//! Gõ thử engine trong terminal: mỗi dòng nhập vào được chuyển như khi gõ trong ứng dụng.
//!
//! cargo run -p ev-engine --example thu            (VNI)
//! cargo run -p ev-engine --example thu -- telex   (Telex)

use ev_engine::{Config, Engine, InputMethod, KeyResult};
use std::io::{self, BufRead, Write};

fn main() {
    let telex = std::env::args().any(|a| a.eq_ignore_ascii_case("telex"));
    let cfg = Config {
        method: if telex {
            InputMethod::Telex
        } else {
            InputMethod::Vni
        },
        ..Config::default()
    };
    let mut engine = Engine::new(cfg);
    println!(
        "Kiểu gõ: {:?}. Gõ một dòng rồi Enter, dòng trống để thoát.",
        cfg.method
    );
    for line in io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.is_empty() {
            break;
        }
        let mut out = String::new();
        for c in line.chars() {
            match engine.key(c) {
                KeyResult::Composing(_) => {}
                KeyResult::Commit(s) => {
                    out.push_str(&s);
                    out.push(c);
                }
                KeyResult::Pass => out.push(c),
            }
        }
        out.push_str(&engine.commit());
        println!("=> {out}");
        io::stdout().flush().ok();
    }
}
