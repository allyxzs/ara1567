
use ara1567::grafico::chart_svg;
use ara1567::json::{parse, Json};
use ara1567::nucleo::{audit, demo, parse_tracks, summary_json};
use ara1567::web::{DICIONARIOS_JSON, PAGE};
use std::collections::BTreeSet;
use std::process::Command;

fn one(json: &str) -> ara1567::nucleo::Summary {
    audit(&parse_tracks(json).unwrap()).unwrap()
}

#[test]
fn ready_track_scores_100() {
    let s = one(r#"{"tracks":[{"title":"Song","streams":1000,"ratePerStream":0.004,
        "masterSharePct":80,"registered":true,"isrc":"X1","publisher":true,
        "writers":[{"name":"Ana","sharePct":100}]}]}"#);
    assert_eq!(s.items[0].status, "ready");
    assert_eq!(s.items[0].score, 100.0);
}

#[test]
fn splits_not_100_blocked() {
    let s = one(r#"{"tracks":[{"title":"Song","streams":1000,"ratePerStream":0.004,
        "masterSharePct":80,"registered":true,"isrc":"X1","publisher":true,
        "writers":[{"name":"Ana","sharePct":50},{"name":"Bo","sharePct":30}]}]}"#);
    assert_eq!(s.items[0].status, "blocked");
    assert!(s.items[0].flags.contains(&"shares_not_100".to_string()));
    assert!(s.recommendations.contains(&"fix_splits".to_string()));
}

#[test]
fn royalty_math_publishing_and_master() {
    // 100000 streams * 0.004 = 400; publishing half 200 (Ana 60% = 120),
    // master half 200 * 80% = 160; estimated total 360.
    let s = one(r#"{"tracks":[{"title":"Song","streams":100000,"ratePerStream":0.004,
        "masterSharePct":80,"registered":true,"isrc":"X1","publisher":true,
        "writers":[{"name":"Ana","sharePct":60},{"name":"Bo","sharePct":40}]}]}"#);
    let it = &s.items[0];
    assert_eq!(it.publishing_pool, 200.0);
    assert_eq!(it.master_pool, 160.0);
    assert_eq!(it.estimated_royalty, 360.0);
    assert_eq!(it.payouts[0].1, 120.0);
}

#[test]
fn paperwork_flags_named() {
    let s = one(r#"{"tracks":[{"title":"Song","streams":0,"ratePerStream":0.004,
        "masterSharePct":10,"registered":false,"isrc":"","publisher":false,
        "writers":[{"name":"Ana","sharePct":100}]}]}"#);
    for f in ["not_registered", "missing_isrc", "no_publisher", "low_master_share", "zero_streams"] {
        assert!(s.items[0].flags.contains(&f.to_string()), "missing {f}");
    }
}

#[test]
fn invalid_inputs_error() {
    assert!(parse_tracks("{nope").is_err());
    assert!(parse_tracks(r#"{"tracks":[]}"#).map(|t| audit(&t)).unwrap().is_err());
    assert!(parse_tracks(r#"{"tracks":[{"title":"S","writers":[]}]}"#)
        .map(|t| audit(&t)).unwrap().is_err());
    let neg = parse_tracks(r#"{"tracks":[{"title":"S","streams":-5,
        "writers":[{"name":"A","sharePct":100}]}]}"#).unwrap();
    assert!(audit(&neg).is_err());
}

#[test]
fn demo_mixed_and_deterministic() {
    let a = demo();
    assert_eq!(a.count, 6);
    assert!(a.items.iter().any(|i| i.status == "blocked"));
    assert!(a.items.iter().any(|i| i.status == "ready"));
    assert_eq!(summary_json(&a), summary_json(&demo()));
    assert!(a.recommendations.contains(&"seek_counsel".to_string()));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("ARA 1567"));
}

#[test]
fn trilingual_dictionaries_same_keys() {
    let root = parse(DICIONARIOS_JSON).unwrap();
    let keys = |lang: &str| -> BTreeSet<String> {
        match root.get(lang).unwrap() {
            Json::Obj(pairs) => pairs.iter().map(|(k, _)| k.clone()).collect(),
            _ => panic!("dict"),
        }
    };
    assert_eq!(keys("pt"), keys("en"));
    assert_eq!(keys("es"), keys("en"));
    if let Json::Obj(langs) = &root {
        assert_eq!(langs.len(), 3);
        for (_, d) in langs {
            if let Json::Obj(pairs) = d {
                for (_, v) in pairs {
                    assert!(!v.as_str().unwrap().trim().is_empty());
                }
            }
        }
    }
}

#[test]
fn page_selector_default_localstorage_no_cdn() {
    for l in ["en", "pt", "es"] {
        assert!(PAGE.contains(&format!("data-lang=\"{l}\"")));
    }
    assert!(PAGE.contains("localStorage.getItem(\"ara1567-lang\") || \"en\""));
    assert!(PAGE.contains("localStorage.setItem(\"ara1567-lang\""));
    assert!(PAGE.contains("<html lang=\"en\">"));
    assert!(!PAGE.contains("https://"));
}

#[test]
fn readmes_link_each_other() {
    let files = ["README.md", "README.pt-BR.md", "README.es.md"];
    for f in files {
        let text = std::fs::read_to_string(f).unwrap();
        let head = &text[..text.len().min(1200)];
        for other in files {
            if other != f { assert!(head.contains(other), "{f} -> {other}"); }
        }
        assert!(text.contains("assets/demo.gif"));
        assert!(text.contains("127.0.0.1:15670"));
    }
}

#[test]
fn cli_demo_and_version() {
    let bin = env!("CARGO_BIN_EXE_ara1567");
    let out = Command::new(bin).arg("demo").output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("Music Rights Notebook"));
    let out = Command::new(bin).arg("--version").output().unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "ara1567 1.0.0");
    let out = Command::new(bin).args(["audit", "exemplo/tracks.json"]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}
