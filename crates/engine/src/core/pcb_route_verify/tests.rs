use serde_json::json;

use crate::core::design::DocId;
use crate::core::job::Job;
use crate::core::pcb_tests::{board, call};
use crate::pcb::drc::code::DrcCode;

use super::{missing_connections, violations};

const ZONE: &str = "(zone (net \"GND\") (layer \"F.Cu\") (uuid \"eeeeeeee-0000-4000-8000-000000000402\") (hatch edge 0.5) (connect_pads yes (clearance 0.2)) (min_thickness 0.2) (filled_areas_thickness no) (fill yes (thermal_gap 0.3) (thermal_bridge_width 0.3)) (polygon (pts (xy 100 100) (xy 120 100) (xy 120 110) (xy 100 110)))) ";

fn pad(index: u32, at: (f64, f64), net: &str) -> String {
    format!(
        "(footprint \"P\" (layer \"F.Cu\") (uuid \"eeeeeeee-0000-4000-8000-0000000001{index:02}\") (at {} {}) \
         (pad \"1\" smd rect (at 0 0) (size 1 1) (layers \"F.Cu\") (net \"{net}\") (uuid \"eeeeeeee-0000-4000-8000-0000000002{index:02}\"))) ",
        at.0, at.1
    )
}

fn segment(index: u32, a: (f64, f64), b: (f64, f64)) -> String {
    format!(
        "(segment (start {} {}) (end {} {}) (width 0.2) (layer \"F.Cu\") (net \"A\") (uuid \"eeeeeeee-0000-4000-8000-0000000003{index:02}\")) ",
        a.0, a.1, b.0, b.1
    )
}

#[test]
fn a_checkpoint_rejects_a_cut_without_locating_the_culprit_but_repair_finds_it() {
    use crate::core::args::Args;
    use crate::core::pcb_route_auto::AUTOROUTE;
    use crate::core::route_safety_tests::zone_board;
    use crate::router::pns_kicad_iface::BoardChange;
    use super::{BaseFills, Entry, Plan, RouterInputs, breaches};

    for (tag, end, clean) in [("cut", 112., false), ("whole", 105., true), ("original", 108., false)] {
        let parts = [segment(1, (110., 98.), (110., 100.)), segment(2, (110., 100.), (110., end))];
        let (mut engine, file) = zone_board(&format!("checkpoint-{tag}"), (110., end), &parts);
        if tag == "original" {
            let text = r#"(version 1)
(rule "project" (constraint clearance (min 3mm)))"#;
            engine.apply_batch(&[call("drc_rules.set", json!({"text": text}))]).unwrap();
        }
        let mut base = engine.design().pcb().clone();
        let mut tracks = std::mem::take(&mut base.tracks).into_inner();
        tracks.sort_by_key(|item| match item {
            super::BoardTrack::Track(t) => t.start.y.min(t.end.y),
            super::BoardTrack::Via(_) => unreachable!(),
        });
        let mut inputs = RouterInputs::of(engine.design(), engine.project.as_ref(), None, None);
        if tag == "original" {
            inputs.add_clearance_rules(r#"
(rule "trial" (constraint clearance (min 0.2mm)))"#);
        }
        let args = Args::parse(AUTOROUTE.args, &json!({"nets":["A"],"vias":false,"timing":true})).unwrap();
        let plan = Plan::read(&base, &file, &args).unwrap();
        let log: Vec<_> = tracks.into_iter().map(|item| Entry {
            changes: vec![BoardChange::Add { item, group: None }], of: vec![0], narrowed: None,
        }).collect();
        assert_eq!(log.len(), 2);
        let job = Job::default();
        let mut fills = BaseFills::default();
        for _ in 0..2 {
            assert_eq!(fills.checkpoint_clean(&plan, &base, &inputs, &log, &job), clean);
        }
        assert_eq!(fills.timing.consecutive_checkpoint_cuts, usize::from(!clean));
        assert_eq!(fills.timing.checkpoint_cuts_by_net.get("GND").copied(), (!clean).then_some(2));
        assert_eq!(fills.timing.bisections, 0);
        assert_eq!(fills.original.is_some(), tag == "original");
        let found = breaches(&plan, &base, &inputs, &log, &mut fills, &job);
        assert_eq!(found.is_empty(), clean);
        if !clean {
            assert_eq!(found[0].0, 1, "{tag}: {}", found[0].1.reason);
            assert_eq!(fills.timing.bisections, 1);
            assert_eq!(fills.timing.repair_candidates_by_net["GND"]["same_layer_track"], 1);
            assert_eq!(fills.timing.island_cuts_by_net["GND"], 3);
        }
        if tag == "cut" {
            let before = fills.timing.refills;
            assert_eq!(breaches(&plan, &base, &inputs, &log, &mut fills, &job)[0].0, 1);
            assert_eq!(fills.timing.refills - before, 1, "the whole board must be rechecked, the identical prefix already cleared the plane");
            let mut shifted = log.clone();
            for (index, entry) in shifted.iter_mut().enumerate() {
                let BoardChange::Add { item: super::BoardTrack::Track(track), .. } = &mut entry.changes[0] else { unreachable!() };
                let join = if index == 0 { &mut track.end } else { &mut track.start };
                join.y = 111_000_000;
            }
            assert_eq!(breaches(&plan, &base, &inputs, &shifted, &mut fills, &job)[0].0, 0, "same track ids, but now the first segment cuts the pour");
        }
    }
}

#[test]
fn zone_fill_uses_an_unsaved_clearance_rule() {
    let items = format!("{ZONE}{}", pad(1, (110.0, 105.0), "A"));
    let mut engine = board("verify-zone-fill", &items);
    engine.apply_batch(&[call("drc_rules.set", json!({"text": "(version 1)\n(rule \"wide\" (constraint clearance (min 2mm)))\n"}))]).unwrap();
    engine.apply_batch(&[call("zone.fill", json!({}))]).unwrap();
    let zone = &engine.design().pcb().zones[0];
    let fill = zone.fills.values().next().expect("the zone filled on its layer");
    assert!(!fill.outlines.is_empty());
    let near = fill
        .outlines
        .iter()
        .flat_map(|chain| &chain.points)
        .map(|point| {
            let dx = (point.x - 110_000_000).abs().saturating_sub(500_000) as f64;
            let dy = (point.y - 105_000_000).abs().saturating_sub(500_000) as f64;
            dx.hypot(dy) as i32
        })
        .min()
        .unwrap();
    assert!(near >= 1_900_000, "the fill came within {near} nm of the foreign pad");
}

#[test]
fn stale_window_fill_connects_ground_until_an_unsaved_clearance_cuts_it() {
    use crate::geom::V2;
    use crate::geom::box2::Box2I;

    let items = format!("{ZONE}{}{}{}", pad(1, (103.0, 105.0), "GND"), pad(2, (117.0, 105.0), "GND"), segment(3, (110.0, 100.0), (110.0, 108.0)));
    let mut engine = board("window-stale-ground", &items);
    let mut candidate = engine.design().pcb().clone();
    candidate.zones[0].un_fill();
    let rect = Box2I::by_corners(V2::new(100_000_000, 100_000_000), V2::new(120_000_000, 110_000_000));
    let codes = [DrcCode::Clearance, DrcCode::StarvedThermal, DrcCode::UnconnectedItems];
    let missing = |engine: &crate::core::Engine| {
        let inputs = super::RouterInputs::of(engine.design(), engine.project.as_ref(), None, None);
        let window = super::window::Window::new(&candidate, &inputs);
        let found = window.check_edit(rect, &codes, &Job::default()).unwrap();
        found.iter().filter(|issue| issue.code == DrcCode::UnconnectedItems).count()
    };
    assert_eq!(missing(&engine), 0);
    engine.apply_batch(&[call("drc_rules.set", json!({"text": "(version 1)\n(rule \"wide\" (constraint clearance (min 5mm)))\n"}))]).unwrap();
    assert_eq!(missing(&engine), 1);
    assert!(!candidate.zones[0].is_filled);
}

#[test]
fn verification_fill_uses_an_unsaved_clearance_rule() {
    let items = format!("{ZONE}{}{}{}", pad(1, (103.0, 105.0), "GND"), pad(2, (117.0, 105.0), "GND"), segment(3, (110.0, 100.0), (110.0, 108.0)));
    let mut engine = board("verify-missing-connections", &items);
    engine.apply_batch(&[call("drc_rules.set", json!({"text": "(version 1)\n(rule \"wide\" (constraint clearance (min 5mm)))\n"}))]).unwrap();
    let file = engine.design().file(DocId::Board).to_path_buf();
    let rules = engine.design().rules_source().to_owned();
    let (missing, _) = missing_connections(&file, engine.design().pcb().clone(), &[0], None, Some(&rules), &Job::default(), None);
    let gnd = engine.design().pcb().nets.iter().position(|net| net == "GND").unwrap() as i32;
    assert!(missing.get(&gnd).copied().unwrap_or(0) >= 1, "GND still connects around the track: {missing:?}");
}

#[test]
fn verification_drc_uses_an_unsaved_length_rule() {
    let items = format!("{}{}{}", pad(1, (100.0, 105.0), "A"), pad(2, (125.0, 105.0), "A"), segment(3, (100.0, 105.0), (125.0, 105.0)));
    let mut engine = board("verify-length", &items);
    engine.apply_batch(&[call("drc_rules.set", json!({"text": "(version 1)\n(rule \"short\" (constraint length (max 10mm)))\n"}))]).unwrap();
    let file = engine.design().file(DocId::Board).to_path_buf();
    let rules = engine.design().rules_source().to_owned();
    let found = violations(&file, None, Some(&rules), engine.design().pcb().clone(), Some(&[DrcCode::LengthOutOfRange]), &[], &Job::default());
    assert!(found.iter().any(|violation| violation.code == DrcCode::LengthOutOfRange), "{:?}", found.iter().map(|violation| violation.code).collect::<Vec<_>>());
}
