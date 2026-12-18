
// ARA 1567 Music Rights Notebook — splits, registration and a simplified
// royalty estimate. Educational model, not accounting or legal advice.
use crate::json::{escape, parse};

#[derive(Debug, Clone)]
pub struct Writer { pub name: String, pub share_pct: f64 }
#[derive(Debug, Clone)]
pub struct Track {
    pub id: String, pub title: String, pub streams: f64, pub rate_per_stream: f64,
    pub sync_fee: f64, pub master_share_pct: f64, pub registered: bool,
    pub isrc: String, pub publisher: bool, pub writers: Vec<Writer>,
}
#[derive(Debug, Clone)]
pub struct Item {
    pub id: String, pub name: String, pub score: f64, pub status: String,
    pub flags: Vec<String>, pub estimated_royalty: f64, pub publishing_pool: f64,
    pub master_pool: f64, pub shares_total: f64, pub payouts: Vec<(String, f64)>,
}
#[derive(Debug, Clone)]
pub struct Summary {
    pub items: Vec<Item>, pub count: usize, pub average_score: f64,
    pub flagged: usize, pub top: String, pub recommendations: Vec<String>,
    pub total_estimated: f64,
}
fn round2(x: f64) -> f64 { (x * 100.0).round() / 100.0 }

pub fn parse_tracks(text: &str) -> Result<Vec<Track>, String> {
    let root = parse(text)?;
    let arr = root.get("tracks").and_then(|v| v.as_arr())
        .ok_or("expected {\"tracks\":[...]}")?;
    let mut tracks = Vec::new();
    for (i, raw) in arr.iter().enumerate() {
        let title = raw.get("title").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        if title.is_empty() { return Err("title must be a non-empty string".into()); }
        let num = |key: &str, default: f64| raw.get(key).and_then(|v| v.as_num()).unwrap_or(default);
        let writers_json = raw.get("writers").and_then(|v| v.as_arr())
            .ok_or("each track needs writers:[{name,sharePct}]")?;
        let mut writers = Vec::new();
        for w in writers_json {
            let name = w.get("name").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
            if name.is_empty() { return Err("writer name must be non-empty".into()); }
            let share = w.get("sharePct").and_then(|v| v.as_num())
                .ok_or("writer sharePct must be a number")?;
            writers.push(Writer { name, share_pct: share });
        }
        tracks.push(Track {
            id: raw.get("id").and_then(|v| v.as_str()).unwrap_or(&format!("T{}", i + 1)).to_string(),
            title,
            streams: num("streams", 0.0),
            rate_per_stream: num("ratePerStream", 0.0),
            sync_fee: num("syncFee", 0.0),
            master_share_pct: num("masterSharePct", 0.0),
            registered: raw.get("registered").and_then(|v| v.as_bool()).unwrap_or(false),
            isrc: raw.get("isrc").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            publisher: raw.get("publisher").and_then(|v| v.as_bool()).unwrap_or(false),
            writers,
        });
    }
    Ok(tracks)
}

pub fn audit(tracks: &[Track]) -> Result<Summary, String> {
    if tracks.is_empty() { return Err("expected at least one track".into()); }
    let mut items = Vec::new();
    for t in tracks {
        if t.writers.is_empty() { return Err(format!("track '{}' has no writers", t.title)); }
        if t.streams < 0.0 || t.rate_per_stream < 0.0 || t.sync_fee < 0.0 {
            return Err("streams, ratePerStream and syncFee must be >= 0".into());
        }
        if !(0.0..=100.0).contains(&t.master_share_pct) {
            return Err("masterSharePct must be 0..100".into());
        }
        for w in &t.writers {
            if !(0.0..=100.0).contains(&w.share_pct) {
                return Err("writer sharePct must be 0..100".into());
            }
        }
        let shares_total: f64 = t.writers.iter().map(|w| w.share_pct).sum();
        let shares_ok = (shares_total - 100.0).abs() <= 0.01;
        let mut flags: Vec<String> = Vec::new();
        let mut score: f64 = if shares_ok { 35.0 } else { flags.push("shares_not_100".into()); 0.0 };
        if t.registered { score += 20.0; } else { flags.push("not_registered".into()); }
        if !t.isrc.trim().is_empty() { score += 15.0; } else { flags.push("missing_isrc".into()); }
        if t.publisher { score += 15.0; } else { flags.push("no_publisher".into()); }
        if t.master_share_pct >= 50.0 { score += 15.0; }
        else if t.master_share_pct >= 20.0 { score += 8.0; flags.push("low_master_share".into()); }
        else { flags.push("low_master_share".into()); }
        if t.streams == 0.0 { flags.push("zero_streams".into()); }
        let total = t.streams * t.rate_per_stream + t.sync_fee;
        let publishing_pool = total / 2.0;
        let master_pool = total / 2.0 * t.master_share_pct / 100.0;
        let payouts: Vec<(String, f64)> = t.writers.iter()
            .map(|w| (w.name.clone(), round2(publishing_pool * w.share_pct / 100.0))).collect();
        let status = if !shares_ok { "blocked" } else if score >= 90.0 { "ready" } else { "review" };
        items.push(Item {
            id: t.id.clone(), name: t.title.clone(), score: round2(score.clamp(0.0, 100.0)),
            status: status.into(), flags,
            estimated_royalty: round2(publishing_pool + master_pool),
            publishing_pool: round2(publishing_pool), master_pool: round2(master_pool),
            shares_total: round2(shares_total), payouts,
        });
    }
    items.sort_by(|a, b| a.score.partial_cmp(&b.score).unwrap().then(a.id.cmp(&b.id)));
    let mut recs: Vec<String> = Vec::new();
    let add = |r: &str, recs: &mut Vec<String>| {
        if !recs.iter().any(|x| x == r) { recs.push(r.to_string()); }
    };
    for it in &items {
        for f in &it.flags {
            match f.as_str() {
                "shares_not_100" => add("fix_splits", &mut recs),
                "not_registered" => add("register_work", &mut recs),
                "missing_isrc" => add("add_isrc", &mut recs),
                "no_publisher" => add("confirm_publisher", &mut recs),
                _ => {}
            }
        }
    }
    add("audit_statements", &mut recs);
    add("seek_counsel", &mut recs);
    let count = items.len();
    let average = round2(items.iter().map(|i| i.score).sum::<f64>() / count as f64);
    let flagged = items.iter().filter(|i| i.status != "ready").count();
    let top = items.iter().max_by(|a, b| a.score.partial_cmp(&b.score).unwrap())
        .map(|i| i.name.clone()).unwrap_or_default();
    let total_estimated = round2(items.iter().map(|i| i.estimated_royalty).sum());
    Ok(Summary { items, count, average_score: average, flagged, top,
        recommendations: recs, total_estimated })
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s.items.iter().map(|it| {
        let flags: Vec<String> = it.flags.iter().map(|f| format!("\"{}\"", escape(f))).collect();
        let payouts: Vec<String> = it.payouts.iter()
            .map(|(n, p)| format!("{{\"name\":\"{}\",\"payout\":{}}}", escape(n), p)).collect();
        format!("{{\"id\":\"{}\",\"name\":\"{}\",\"score\":{},\"status\":\"{}\",\"flags\":[{}],\
\"metrics\":{{\"estimatedRoyalty\":{},\"publishingPool\":{},\"masterPool\":{},\"sharesTotal\":{},\"writers\":[{}]}}}}",
            escape(&it.id), escape(&it.name), it.score, it.status, flags.join(","),
            it.estimated_royalty, it.publishing_pool, it.master_pool, it.shares_total, payouts.join(","))
    }).collect();
    let recs: Vec<String> = s.recommendations.iter().map(|r| format!("\"{}\"", escape(r))).collect();
    format!("{{\"items\":[{}],\"summary\":{{\"count\":{},\"averageScore\":{},\"flagged\":{},\
\"top\":\"{}\",\"totalEstimated\":{},\"recommendations\":[{}]}}}}",
        items.join(","), s.count, s.average_score, s.flagged, escape(&s.top),
        s.total_estimated, recs.join(","))
}

fn w(name: &str, share: f64) -> Writer { Writer { name: name.into(), share_pct: share } }
pub fn demo_tracks() -> Vec<Track> {
    vec![
        Track { id: "T1".into(), title: "Midnight Groove (fictional)".into(), streams: 420_000.0,
            rate_per_stream: 0.004, sync_fee: 0.0, master_share_pct: 80.0, registered: true,
            isrc: "BRXXX2600001".into(), publisher: true, writers: vec![w("Ana", 60.0), w("Bruno", 40.0)] },
        Track { id: "T2".into(), title: "Unfinished Splits (fictional)".into(), streams: 85_000.0,
            rate_per_stream: 0.0035, sync_fee: 0.0, master_share_pct: 50.0, registered: false,
            isrc: "".into(), publisher: false, writers: vec![w("Ana", 50.0), w("Caio", 30.0)] },
        Track { id: "T3".into(), title: "Sync Placement Song (fictional)".into(), streams: 1_200_000.0,
            rate_per_stream: 0.0042, sync_fee: 2500.0, master_share_pct: 100.0, registered: true,
            isrc: "BRXXX2600003".into(), publisher: true, writers: vec![w("Duda", 100.0)] },
        Track { id: "T4".into(), title: "Bedroom Demo (fictional)".into(), streams: 0.0,
            rate_per_stream: 0.004, sync_fee: 0.0, master_share_pct: 100.0, registered: false,
            isrc: "".into(), publisher: false, writers: vec![w("Enzo", 70.0), w("Fefa", 30.0)] },
        Track { id: "T5".into(), title: "Label Release (fictional)".into(), streams: 2_800_000.0,
            rate_per_stream: 0.0038, sync_fee: 0.0, master_share_pct: 18.0, registered: true,
            isrc: "BRXXX2600005".into(), publisher: true, writers: vec![w("Gabi", 45.0), w("Heitor", 35.0), w("Iris", 20.0)] },
        Track { id: "T6".into(), title: "Co-write Ballad (fictional)".into(), streams: 310_000.0,
            rate_per_stream: 0.004, sync_fee: 400.0, master_share_pct: 65.0, registered: true,
            isrc: "BRXXX2600006".into(), publisher: false, writers: vec![w("Ana", 50.0), w("Duda", 50.0)] },
    ]
}
pub fn demo() -> Summary { audit(&demo_tracks()).expect("demo tracks are valid") }
