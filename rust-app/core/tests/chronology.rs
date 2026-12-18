#![cfg(feature = "storage")]

use std::{fs, time::Instant};

use loreforge_core::{chronology::*, workspace::Workspaces};

const FILE: &str = "chronology.loreforge.json";

fn tick(n: i128) -> Tick {
    Tick::new(n).unwrap()
}

fn moment(n: i128) -> Moment {
    Moment {
        axis: "world".into(),
        tick: tick(n),
    }
}

fn date(n: i128) -> DateRef {
    DateRef::Moment { moment: moment(n) }
}

fn exact(n: i128) -> Evidence {
    Evidence::Exact { date: date(n) }
}

fn range(a: i128, b: i128) -> Evidence {
    Evidence::Range {
        earliest: Box::new(date(a)),
        latest: Box::new(date(b)),
    }
}

fn calendar() -> Calendar {
    let month = Segment {
        name: "Rains".into(),
        kind: SegmentKind::Month,
        days: 3,
        advances_week: true,
    };
    let festival = Segment {
        name: "Lanterns".into(),
        kind: SegmentKind::Intercalary,
        days: 2,
        advances_week: false,
    };
    Calendar {
        id: "moon".into(),
        name: "Moon Calendar".into(),
        axis: "world".into(),
        year_zero: false,
        eras: vec![Era {
            id: "before".into(),
            name: "Before Dawn".into(),
            anchor_year: -1,
            first_label: 1,
            year_zero: None,
            descending: true,
            years: 6,
        }],
        rules: vec![Rule {
            id: "old".into(),
            anchor: tick(-60),
            anchor_year: 0,
            anchor_day: 2,
            ticks_per_day: 60,
            clock: vec![
                Subdivision {
                    name: "watch".into(),
                    radix: 5,
                },
                Subdivision {
                    name: "bell".into(),
                    radix: 3,
                },
            ],
            weekdays: vec!["Ash".into(), "Salt".into(), "Sand".into(), "Wind".into()],
            anchor_weekday: 1,
            patterns: vec![vec![month.clone()], vec![month, festival]],
            cycle: vec![0, 1, 1],
            overrides: vec![
                YearOverride {
                    year: -5,
                    pattern: 0,
                },
                YearOverride {
                    year: 0,
                    pattern: 1,
                },
            ],
        }],
    }
}

fn civil(rule: &str, year: i64, day: u32, time: u64) -> CivilDate {
    CivilDate {
        rule: rule.into(),
        era: None,
        year,
        day,
        time,
    }
}

#[test]
fn sparse_irregular_years_weeks_clock_and_negative_era_round_trip() {
    let calendar = calendar();
    let engine = CalendarEngine::new(&calendar).unwrap();
    assert_eq!(
        engine.to_moment(&civil("old", 1, 1, 0)).unwrap(),
        moment(-120)
    );
    assert_eq!(
        engine.to_moment(&civil("old", -1, 5, 59)).unwrap(),
        moment(-121)
    );
    assert!(engine.to_moment(&civil("old", 0, 1, 0)).is_err());
    assert!(engine.to_moment(&civil("old", -5, 4, 0)).is_err());
    assert!(engine.to_moment(&civil("old", -5, 3, 0)).is_ok());
    let holiday = engine
        .date_in_segment("old", None, 1, "Lanterns", 1, 17)
        .unwrap();
    assert_eq!(holiday.day, 4);
    let parts = engine.date_parts(&holiday).unwrap();
    assert_eq!(parts.weekday, None);
    assert_eq!(parts.clock, [1, 1]);
    assert_eq!(parts.remaining_ticks, 1);
    assert_eq!(engine.clock_ticks("old", &[1, 1], 1).unwrap(), 17);
    assert!(engine.clock_ticks("old", &[5, 0], 0).is_err());
    let last = engine.date_parts(&civil("old", 1, 3, 0)).unwrap();
    let next = engine.date_parts(&civil("old", 2, 1, 0)).unwrap();
    assert_eq!(last.weekday.as_deref(), Some("Sand"));
    assert_eq!(next.weekday.as_deref(), Some("Wind"));
    let before = engine.civil_at(&moment(-121), Some("before")).unwrap();
    assert_eq!(before.year, 1);
    assert_eq!(engine.to_moment(&before).unwrap(), moment(-121));
    for value in (-99_999..=99_999).step_by(13) {
        assert_eq!(
            engine
                .to_moment(&engine.civil_at(&moment(value), None).unwrap())
                .unwrap(),
            moment(value)
        );
    }
    for year in [-YEAR_LIMIT, -8_000_000_000, 8_000_000_000, YEAR_LIMIT] {
        let label = civil("old", year, 1, 59);
        assert_eq!(
            engine
                .civil_at(&engine.to_moment(&label).unwrap(), None)
                .unwrap(),
            label
        );
    }
    assert!(moment(TICK_LIMIT).add_ticks(1).is_err());
    assert_eq!(moment(-7).subtract_ticks(9).unwrap(), moment(-16));
    assert_eq!(
        engine
            .completed_years(
                &engine.to_moment(&civil("old", -1, 5, 30)).unwrap(),
                &engine.to_moment(&civil("old", 1, 5, 29)).unwrap()
            )
            .unwrap(),
        0
    );
}

#[test]
fn reform_cuts_a_day_and_conversion_preserves_subdivision_remainders() {
    let mut old = calendar();
    let mut reform = old.rules[0].clone();
    reform.id = "reform".into();
    reform.anchor = tick(13);
    reform.anchor_year = 1_000;
    reform.anchor_day = 3;
    reform.ticks_per_day = 7;
    reform.clock.clear();
    reform.weekdays.clear();
    reform.anchor_weekday = 0;
    reform.patterns = vec![vec![Segment {
        name: "Orbit".into(),
        kind: SegmentKind::Days,
        days: 400,
        advances_week: false,
    }]];
    reform.cycle = vec![0];
    reform.overrides.clear();
    old.rules.push(reform.clone());
    let mut other = Calendar {
        id: "other".into(),
        name: "Other".into(),
        axis: "world".into(),
        year_zero: true,
        eras: Vec::new(),
        rules: vec![reform],
    };
    other.rules[0].anchor = tick(8);
    let unrelated = Calendar {
        id: "elsewhere".into(),
        axis: "elsewhere".into(),
        ..other.clone()
    };
    let doc = Chronology {
        calendars: vec![old, other, unrelated],
        ..Default::default()
    };
    let engine = ChronologyEngine::new(&doc).unwrap();
    assert_eq!(
        engine.convert(&date(12), "moon", None).unwrap(),
        civil("old", 1, 3, 12)
    );
    assert_eq!(
        engine.convert(&date(13), "moon", None).unwrap(),
        civil("reform", 1001, 3, 0)
    );
    assert_eq!(
        engine.convert(&date(13), "other", None).unwrap(),
        civil("reform", 1000, 3, 5)
    );
    assert!(engine.convert(&date(13), "elsewhere", None).is_err());
    assert!(engine
        .calendar("moon")
        .unwrap()
        .to_moment(&civil("old", 1, 3, 13))
        .is_err());
    assert!(engine
        .calendar("moon")
        .unwrap()
        .to_moment(&civil("reform", 1001, 2, 6))
        .is_err());
    assert_eq!(
        engine
            .calendar("moon")
            .unwrap()
            .date_parts(&civil("reform", 1001, 3, 5))
            .unwrap()
            .weekday,
        None
    );
    assert!(engine
        .calendar("moon")
        .unwrap()
        .completed_years(&moment(12), &moment(13))
        .is_err());
}

fn event(id: &str, occurrence: Occurrence) -> Event {
    Event {
        id: id.into(),
        title: id.into(),
        description: String::new(),
        axis: "world".into(),
        occurrence,
        canon: Canon::Canonical,
        track: String::new(),
        category: None,
        color: None,
        participants: Vec::new(),
        locations: Vec::new(),
        articles: Vec::new(),
        atlas: Vec::new(),
        parent: None,
        relations: Vec::new(),
        notes: String::new(),
        sources: Vec::new(),
        exception: String::new(),
    }
}

#[test]
fn uncertainty_open_ends_and_causality_remain_distinct() {
    let root = event(
        "root",
        Occurrence::Span {
            start: exact(10),
            end: exact(40),
        },
    );
    let mut early = event("early", Occurrence::Instant { at: exact(9) });
    early.parent = Some(root.id.clone());
    early.relations = vec![Relation {
        event: root.id.clone(),
        kind: RelationKind::DependsOn,
        requires_precedence: true,
        exception: "A message travels backwards in this setting.".into(),
    }];
    let mut uncertain = event(
        "uncertain",
        Occurrence::Instant {
            at: Evidence::Approximate {
                earliest: Box::new(date(8)),
                latest: Box::new(date(15)),
                label: "After the fires".into(),
            },
        },
    );
    uncertain.parent = Some(root.id.clone());
    let incomplete = event(
        "incomplete",
        Occurrence::Span {
            start: exact(20),
            end: Evidence::Unknown,
        },
    );
    let unknown = event(
        "unknown",
        Occurrence::Instant {
            at: Evidence::Unknown,
        },
    );
    let reversed = event(
        "reversed",
        Occurrence::Span {
            start: exact(50),
            end: exact(30),
        },
    );
    let variable = event(
        "variable",
        Occurrence::Span {
            start: range(18, 24),
            end: range(21, 40),
        },
    );
    let doc = Chronology {
        events: vec![
            root, early, uncertain, incomplete, unknown, reversed, variable,
        ],
        ..Default::default()
    };
    let engine = ChronologyEngine::new(&doc).unwrap();
    let diagnostics = engine.diagnostics();
    for (id, severity) in [
        ("early", Severity::Contradiction),
        ("early", Severity::Exception),
        ("uncertain", Severity::Uncertain),
        ("incomplete", Severity::Incomplete),
        ("unknown", Severity::Incomplete),
        ("reversed", Severity::Contradiction),
    ] {
        assert!(diagnostics
            .iter()
            .any(|d| d.event == id && d.severity == severity));
    }
    assert_eq!(engine.overlap("early", "root").unwrap(), Overlap::None);
    assert_eq!(
        engine.overlap("uncertain", "root").unwrap(),
        Overlap::Possible
    );
    assert_eq!(
        engine.overlap("incomplete", "root").unwrap(),
        Overlap::Unknown
    );
    assert_eq!(
        engine.timing(&doc.events[6]).unwrap().duration_bounds(),
        Some((0, 22))
    );
    assert_eq!(
        engine.timing(&doc.events[5]).unwrap().duration_bounds(),
        None
    );
    let index = engine.timeline("world");
    assert_eq!(index.undated(), ["reversed", "unknown"]);
    assert_eq!(
        index.query(tick(1_000), tick(2_000), 0, 10, |_| true)[0].id,
        "incomplete"
    );
}

fn feature(map: &str, id: &str) -> AtlasTarget {
    AtlasTarget::Feature {
        map: map.repeat(32),
        era: "present".into(),
        feature: id.into(),
    }
}

fn geography(
    id: &str,
    target: AtlasTarget,
    from: Option<i128>,
    until: Option<i128>,
) -> HistoricalState {
    HistoricalState {
        id: id.into(),
        target,
        axis: "world".into(),
        from: from.map(date),
        until: until.map(date),
        name: id.into(),
        owner: String::new(),
        condition: String::new(),
        events: Vec::new(),
    }
}

#[test]
fn historical_atlas_windows_select_only_the_relevant_map_and_axis() {
    let old = feature("b", "old-border");
    let new = feature("b", "new-border");
    let mut doc = Chronology {
        geography: vec![
            geography("old", old.clone(), None, Some(30)),
            geography("new", new.clone(), Some(30), None),
            geography(
                "other",
                AtlasTarget::Era {
                    map: "c".repeat(32),
                    era: "present".into(),
                },
                Some(100),
                None,
            ),
            geography(
                "layer",
                AtlasTarget::Layer {
                    map: "b".repeat(32),
                    era: "present".into(),
                    layer: "places".into(),
                },
                Some(0),
                None,
            ),
            geography(
                "past-era",
                AtlasTarget::Era {
                    map: "b".repeat(32),
                    era: "past".into(),
                },
                None,
                Some(50),
            ),
        ],
        ..Default::default()
    };
    let engine = ChronologyEngine::new(&doc).unwrap();
    let map = "b".repeat(32);
    let before = engine.atlas_at(&map, &moment(29));
    assert!(before.visible(&old) && !before.visible(&new));
    let after = engine.atlas_at(&map, &moment(30));
    assert!(!after.visible(&old) && after.visible(&new));
    assert_eq!(after.active().count(), 3);
    assert_eq!(
        engine
            .atlas_at(
                &map,
                &Moment {
                    axis: "distant".into(),
                    tick: tick(30)
                }
            )
            .active()
            .count(),
        0
    );
    doc.geography
        .push(geography("overlap", old, Some(29), Some(31)));
    assert!(ChronologyEngine::new(&doc).is_err());
}

#[test]
fn range_index_matches_brute_force_and_caps_simultaneous_results() {
    let doc = synthetic(12_000);
    let engine = ChronologyEngine::new(&doc).unwrap();
    let index = engine.timeline("world");
    for lower in [-10_000, -500, -1, 0, 1, 700, 10_000] {
        let upper = lower + 200;
        let actual = index
            .query(tick(lower), tick(upper), 77, 80, |_| true)
            .into_iter()
            .map(|row| row.id.as_str())
            .collect::<Vec<_>>();
        let mut expected = doc
            .events
            .iter()
            .filter_map(|event| {
                let t = engine.timing(event).unwrap();
                let start = t.start.map_or(-TICK_LIMIT, |b| b.earliest.get());
                let end = t.end.map_or(TICK_LIMIT, |b| b.latest.get());
                (start <= upper && end >= lower).then_some((start, end, event.id.as_str()))
            })
            .collect::<Vec<_>>();
        expected.sort_unstable();
        assert_eq!(
            actual,
            expected
                .into_iter()
                .skip(77)
                .take(80)
                .map(|tuple| tuple.2)
                .collect::<Vec<_>>()
        );
    }
    assert_eq!(index.query(tick(0), tick(0), 0, 80, |_| true).len(), 80);
}

fn synthetic(size: usize) -> Chronology {
    Chronology {
        events: (0..size)
            .map(|index| {
                let value = (index as i128 * 917) % 3_101 - 2_000;
                let occurrence = match index % 5 {
                    0 => Occurrence::Instant { at: exact(0) },
                    1 => Occurrence::Span {
                        start: exact(value),
                        end: Evidence::Unknown,
                    },
                    2 => Occurrence::Span {
                        start: Evidence::Unknown,
                        end: exact(value + 2_000),
                    },
                    3 => Occurrence::Span {
                        start: range(value - 100, value + 30),
                        end: exact(value + 250),
                    },
                    _ => Occurrence::Span {
                        start: exact(value - 50),
                        end: range(value + 8, value + 4_000),
                    },
                };
                event(&format!("event-{index:05}"), occurrence)
            })
            .collect(),
        ..Default::default()
    }
}

#[test]
#[ignore = "release timing workload"]
fn chronology_timeline_benchmark() {
    let doc = synthetic(MAX_EVENTS);
    let start = Instant::now();
    let engine = ChronologyEngine::new(&doc).unwrap();
    let index = engine.timeline("world");
    let build = start.elapsed();
    let start = Instant::now();
    let mut total = 0;
    for query in 0..1_000 {
        let time = i128::from((query * 413) % 3_000 - 1_500);
        total += index
            .query(tick(time), tick(time + 60), 0, 80, |_| true)
            .len();
    }
    assert_eq!(total, 80_000);
    println!(
        "{} events, validation and index {:?}, 1000 queries {:?}; {} selected rows",
        doc.events.len(),
        build,
        start.elapsed(),
        total
    );
}

fn upsert_event(id: &str) -> ChronologyEdit {
    ChronologyEdit::Event {
        event: Box::new(event(id, Occurrence::Instant { at: exact(7) })),
    }
}

#[test]
fn recovery_handles_interruption_stale_tokens_and_conflicting_disk_edits() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _) = Workspaces::open(dir.path()).unwrap();
    let path = dir.path().join("world").join(FILE);
    let initial = app.chronology_open().unwrap();
    let draft = app
        .chronology_edit(&initial.token, upsert_event("founding"))
        .unwrap();
    assert!(draft.dirty && draft.can_undo);
    assert!(!path.exists());
    assert!(app
        .chronology_edit(&initial.token, upsert_event("stale"))
        .is_err());
    assert!(app
        .commit_chronology("unsafe")
        .unwrap_err()
        .contains("draft"));
    // Emulate interruption just after the atomic rename but before the response.
    fs::write(&path, serde_json::to_vec_pretty(&draft.document).unwrap()).unwrap();
    drop(app);
    let (app, _) = Workspaces::open(dir.path()).unwrap();
    let saved = app.chronology_open().unwrap();
    assert!(!saved.dirty && saved.can_undo);
    assert!(
        app.chronology_action(&saved.token, ChronologyAction::Undo)
            .unwrap()
            .dirty
    );
    let undone = app.chronology_open().unwrap();
    assert!(undone.document.events.is_empty());
    let redone = app
        .chronology_action(&undone.token, ChronologyAction::Redo)
        .unwrap();
    assert!(!redone.dirty && redone.document == saved.document);
    let draft = app
        .chronology_edit(&redone.token, upsert_event("new"))
        .unwrap();
    fs::write(&path, b"{interrupted external write").unwrap();
    let conflict = app.chronology_open().unwrap();
    assert!(conflict.conflict && conflict.document == draft.document);
    assert!(app
        .chronology_action(&conflict.token, ChronologyAction::Save)
        .is_err());
    assert!(app
        .chronology_action(&conflict.token, ChronologyAction::Discard)
        .is_err());
    assert_eq!(fs::read(&path).unwrap(), b"{interrupted external write");
    let other = Chronology {
        events: vec![event("external", Occurrence::Instant { at: exact(12) })],
        ..Default::default()
    };
    fs::write(&path, serde_json::to_vec(&other).unwrap()).unwrap();
    let external = app
        .chronology_action(&conflict.token, ChronologyAction::Discard)
        .unwrap();
    assert_eq!(external.document, other);
}

#[test]
fn oversized_disk_copy_leaves_the_pending_chronology_recoverable() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _) = Workspaces::open(dir.path()).unwrap();
    let path = dir.path().join("world").join(FILE);
    let initial = app.chronology_open().unwrap();
    let draft = app
        .chronology_edit(&initial.token, upsert_event("founding"))
        .unwrap();
    assert!(draft.dirty && !path.exists());

    let oversized = 16 * 1024 * 1024 + 1;
    fs::File::create(&path).unwrap().set_len(oversized).unwrap();
    drop(app);
    let (app, _) = Workspaces::open(dir.path()).unwrap();
    let recovered = app.chronology_open().unwrap();
    assert!(recovered.dirty && recovered.conflict);
    assert_eq!(recovered.document, draft.document);
    assert!(app
        .chronology_edit(&recovered.token, upsert_event("second"))
        .is_err());
    for action in [
        ChronologyAction::Save,
        ChronologyAction::Undo,
        ChronologyAction::Discard,
    ] {
        assert!(app.chronology_action(&recovered.token, action).is_err());
    }
    assert!(app
        .commit_chronology("unsafe")
        .unwrap_err()
        .contains("draft"));
    assert_eq!(fs::metadata(&path).unwrap().len(), oversized);
    assert_eq!(app.chronology_open().unwrap(), recovered);

    fs::remove_file(&path).unwrap();
    let ready = app.chronology_open().unwrap();
    assert!(ready.dirty && !ready.conflict);
    let saved = app
        .chronology_action(&ready.token, ChronologyAction::Save)
        .unwrap();
    assert!(!saved.dirty && !saved.conflict);
    assert_eq!(saved.document, draft.document);
}

#[test]
fn save_is_atomic_and_explicit_decimals_survive_json_and_ipc() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _) = Workspaces::open(dir.path()).unwrap();
    let initial = app.chronology_open().unwrap();
    let very_old = -(1_i128 << 90) + 41;
    let event = event(
        "world-begins",
        Occurrence::Instant {
            at: exact(very_old),
        },
    );
    let draft = app
        .chronology_edit(
            &initial.token,
            ChronologyEdit::Event {
                event: Box::new(event.clone()),
            },
        )
        .unwrap();
    let path = dir.path().join("world").join(FILE);
    let saved = app
        .chronology_action(&draft.token, ChronologyAction::Save)
        .unwrap();
    assert!(!saved.dirty);
    let bytes = fs::read_to_string(&path).unwrap();
    assert!(bytes.contains(&format!("\"{very_old}\"")));
    assert_eq!(
        serde_json::from_str::<Chronology>(&bytes).unwrap().events,
        [event]
    );
    assert!(serde_json::from_str::<Tick>("9007199254740995").is_err());
    assert!(serde_json::from_str::<Tick>("\"-0\"").is_err());
}

#[test]
fn a_later_external_edit_does_not_resurrect_a_completed_draft() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _) = Workspaces::open(dir.path()).unwrap();
    let first = app.chronology_open().unwrap();
    let draft = app
        .chronology_edit(&first.token, upsert_event("historical"))
        .unwrap();
    let saved = app
        .chronology_action(&draft.token, ChronologyAction::Save)
        .unwrap();
    assert!(!saved.dirty && saved.can_undo);
    fs::write(
        dir.path().join("world").join(FILE),
        r#"{"version":1,"events":[]}"#,
    )
    .unwrap();
    let changed = app.chronology_open().unwrap();
    assert!(!changed.dirty && !changed.conflict && !changed.can_undo);
    assert!(changed.document.events.is_empty());
    assert!(app
        .chronology_action(&saved.token, ChronologyAction::Undo)
        .is_err());
    let replacement = app
        .chronology_edit(&changed.token, upsert_event("revised"))
        .unwrap();
    assert_eq!(replacement.document.events[0].id, "revised");
}

#[test]
#[ignore = "synthetic chronology scale and storage measurements"]
fn chronology_scale() {
    for size in [10_000, 50_000, 100_000] {
        let mut doc = synthetic(size);
        if size > MAX_EVENTS {
            let start = Instant::now();
            assert!(ChronologyEngine::new(&doc).is_err());
            println!("{size} single-document rejection {:?}", start.elapsed());
        }
        let mut other = calendar();
        other.id = "sun".into();
        other.rules[0].ticks_per_day = 105;
        doc.calendars = vec![calendar(), other];
        for (i, item) in doc.events.iter_mut().enumerate().step_by(10) {
            item.occurrence = Occurrence::Instant {
                at: Evidence::Exact {
                    date: DateRef::Civil {
                        calendar: doc.calendars[i / 10 % 2].id.clone(),
                        date: civil("old", (i as i64 - 40_001) * 300_000, 1, 1),
                    },
                },
            };
        }
        doc.geography = (0..10_000)
            .map(|i| {
                let start = (i % 20 - 10) * 100;
                let mut state = geography(
                    &format!("state-{i}"),
                    feature("a", &format!("region-{}", i / 20)),
                    Some(start),
                    Some(start + 100),
                );
                state.owner = format!("owner-{}", i % 20);
                state
            })
            .collect();
        let mut docs = Vec::new();
        if size > MAX_EVENTS {
            docs.push(Chronology {
                events: doc.events.split_off(MAX_EVENTS),
                calendars: doc.calendars.clone(),
                ..Default::default()
            });
        }
        docs.push(doc);
        let start = Instant::now();
        let engines: Vec<_> = docs
            .iter()
            .map(|d| ChronologyEngine::new(d).unwrap())
            .collect();
        let validation = start.elapsed();
        let start = Instant::now();
        let indexes: Vec<_> = engines.iter().map(|e| e.timeline("world")).collect();
        let build = start.elapsed();
        let start = Instant::now();
        for i in 0..1000 {
            let index = &indexes[i % indexes.len()];
            let t = (i as i128 * 413) % 3000 - 1500;
            assert_eq!(
                index.query(tick(t), tick(t + 60), 0, 80, |_| true).len(),
                80
            );
        }
        let queries = start.elapsed();
        let history = engines.last().unwrap().atlas_index(&"a".repeat(32));
        let start = Instant::now();
        for i in -100..100 {
            assert_eq!(history.at(&moment(i * 10)).active().count(), 500);
        }
        let scrub = start.elapsed();
        println!("{size} events, {} docs, validation {validation:?}, index {build:?}, 1000 queries {queries:?}, 200 atlas dates {scrub:?}", docs.len());
        if size == 10_000 {
            let dir = tempfile::tempdir().unwrap();
            let (app, _) = Workspaces::open(dir.path()).unwrap();
            let bytes = serde_json::to_vec(&docs[0]).unwrap();
            fs::write(dir.path().join("world").join(FILE), bytes).unwrap();
            let start = Instant::now();
            let opened = app.chronology_open().unwrap();
            let load = start.elapsed();
            let start = Instant::now();
            let draft = app
                .chronology_edit(&opened.token, upsert_event("addition"))
                .unwrap();
            let edit = start.elapsed();
            let start = Instant::now();
            let saved = app
                .chronology_action(&draft.token, ChronologyAction::Save)
                .unwrap();
            assert_eq!(saved.document.events.len(), size + 1);
            println!(
                "Open {load:?}, journal edit {edit:?}, save {:?}",
                start.elapsed()
            );
        }
        if let Ok(status) = fs::read_to_string("/proc/self/status") {
            let peak = status.lines().find(|s| s.starts_with("VmHWM")).unwrap();
            println!("{peak}");
        }
    }
}

#[test]
fn generated_calendars_match_a_day_by_day_oracle() {
    // Independent reference: walk years and days from the anchor, never use prefixes.
    for seed in 0..24 {
        let mut cal = calendar();
        cal.year_zero = seed % 2 == 0;
        let rule = &mut cal.rules[0];
        rule.anchor = tick(i128::from(seed * 97 - 500));
        rule.anchor_day = 1;
        rule.clock.clear();
        rule.ticks_per_day = (seed + 1) as u64;
        rule.cycle = (0..=seed % 7)
            .map(|i| ((i * 7 + seed) % 2) as u16)
            .collect();
        rule.patterns[0][0].days = (seed % 9 + 1) as u32;
        let rule = &cal.rules[0];
        let engine = CalendarEngine::new(&cal).unwrap();
        let pattern = |year: i64| {
            let index = rule
                .overrides
                .iter()
                .find(|o| o.year == year)
                .map(|o| o.pattern)
                .unwrap_or(rule.cycle[year.rem_euclid(rule.cycle.len() as i64) as usize]);
            &rule.patterns[index as usize]
        };
        let mut cursor = rule.anchor.get();
        let mut weekday = i64::from(rule.anchor_weekday);
        let unit = i128::from(rule.ticks_per_day);
        for year in -30..0 {
            for segment in pattern(year) {
                cursor -= i128::from(segment.days) * unit;
                if segment.advances_week {
                    weekday -= i64::from(segment.days);
                }
            }
        }
        for year in -30..=30 {
            let label = year + i64::from(!cal.year_zero && year >= 0);
            let mut ordinal = 0;
            for segment in pattern(year) {
                for day in 1..=segment.days {
                    ordinal += 1;
                    for time in [0, rule.ticks_per_day - 1] {
                        let input = civil("old", label, ordinal, time);
                        let expected = moment(cursor + i128::from(time));
                        assert_eq!(engine.to_moment(&input).unwrap(), expected);
                        assert_eq!(engine.civil_at(&expected, None).unwrap(), input);
                        let parts = engine.date_parts(&input).unwrap();
                        assert_eq!(parts.day_in_segment, day);
                        let name = segment
                            .advances_week
                            .then(|| rule.weekdays[weekday.rem_euclid(4) as usize].clone());
                        assert_eq!(parts.weekday, name);
                    }
                    cursor += unit;
                    weekday += i64::from(segment.advances_week);
                }
            }
            let invalid = civil("old", label, ordinal + 1, 0);
            assert!(engine.to_moment(&invalid).is_err());
        }
    }
}

#[test]
fn extreme_labels_durations_and_cross_calendar_conversions() {
    let mut cal = calendar();
    cal.eras[0].anchor_year = YEAR_LIMIT;
    let engine = CalendarEngine::new(&cal).unwrap();
    let mut last = civil("old", 1, 1, 0);
    last.era = Some("before".into());
    let today = engine.to_moment(&last).unwrap();
    let born = engine.to_moment(&civil("old", YEAR_LIMIT, 1, 0)).unwrap();
    assert_eq!(engine.completed_years(&born, &today).unwrap(), 1);
    assert_eq!(engine.civil_at(&today, Some("before")).unwrap(), last);
    assert!(today.add_ticks(i128::MAX).is_err());
    assert!(today.subtract_ticks(i128::MIN).is_err());
    assert!(moment(-TICK_LIMIT).subtract_ticks(1).is_err());
    let mut other = calendar();
    other.year_zero = true;
    other.rules[0].ticks_per_day = 105;
    other.rules[0].anchor = tick(93);
    let target = CalendarEngine::new(&other).unwrap();
    for year in [-9_000_000_000, -1, 1, 9_000_000_000] {
        for time in 0..60 {
            let original = civil("old", year, 2, time);
            let when = engine.to_moment(&original).unwrap();
            let converted = target.civil_at(&when, None).unwrap();
            let back = target.to_moment(&converted).unwrap();
            assert_eq!(engine.civil_at(&back, None).unwrap(), original);
        }
    }
}

#[test]
fn instant_duration_and_impossible_containment_preserve_uncertainty() {
    let parent = event("parent", Occurrence::Instant { at: range(0, 20) });
    let mut child = event(
        "child",
        Occurrence::Span {
            start: range(2, 4),
            end: range(8, 12),
        },
    );
    child.parent = Some(parent.id.clone());
    let unknown = event(
        "unknown",
        Occurrence::Instant {
            at: Evidence::Unknown,
        },
    );
    let doc = Chronology {
        events: vec![parent, child, unknown],
        ..Default::default()
    };
    let engine = ChronologyEngine::new(&doc).unwrap();
    let timing = engine.timing(&doc.events[2]).unwrap();
    assert_eq!(timing.duration_bounds(), Some((0, 0)));
    assert_eq!(timing.start, None);
    assert!(engine
        .diagnostics()
        .iter()
        .any(|issue| issue.event == "child" && issue.severity == Severity::Contradiction));
}

#[test]
fn indexed_history_matches_scan_across_gaps_and_ownership_transitions() {
    let target = feature("a", "port");
    let mut old = geography("first", target.clone(), None, Some(-10));
    old.events.push("missing".into());
    let mut alternate = geography("other", target.clone(), None, None);
    alternate.axis = "alternative".into();
    let doc = Chronology {
        geography: vec![
            geography("last", target.clone(), Some(10), None),
            alternate,
            old,
            geography("middle", target.clone(), Some(0), Some(10)),
        ],
        ..Default::default()
    };
    let engine = ChronologyEngine::new(&doc).unwrap();
    assert!(engine.diagnostics().iter().any(|d| d.event == "missing"));
    let index = engine.atlas_index(target.map_id());
    for axis in ["world", "alternative", "absent"] {
        for t in [-TICK_LIMIT, -11, -10, -1, 0, 9, 10, TICK_LIMIT] {
            let mut when = moment(t);
            when.axis = axis.into();
            let scan = engine.atlas_at(target.map_id(), &when);
            let fast = index.at(&when);
            assert_eq!(scan.visible(&target), fast.visible(&target));
            assert!(scan.active().eq(fast.active()));
            assert!(scan.inactive().eq(fast.inactive()));
        }
    }
}

#[test]
fn clean_history_expires_on_a_whitespace_only_external_rewrite() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _) = Workspaces::open(dir.path()).unwrap();
    let first = app.chronology_open().unwrap();
    let draft = app
        .chronology_edit(&first.token, upsert_event("first"))
        .unwrap();
    let saved = app
        .chronology_action(&draft.token, ChronologyAction::Save)
        .unwrap();
    let path = dir.path().join("world").join(FILE);
    let compact = serde_json::to_vec(&saved.document).unwrap();
    fs::write(&path, &compact).unwrap();
    let current = app.chronology_open().unwrap();
    assert_ne!(saved.token, current.token);
    assert!(!current.can_undo && !current.dirty);
    assert!(app
        .chronology_action(&saved.token, ChronologyAction::Undo)
        .is_err());
    assert_eq!(fs::read(path).unwrap(), compact);
}

#[test]
fn rewriting_the_journal_without_changing_its_embedded_token_invalidates_edits() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _) = Workspaces::open(dir.path()).unwrap();
    let draft = app
        .chronology_edit("empty", upsert_event("founding"))
        .unwrap();
    let path = fs::read_dir(dir.path().join("chronology-drafts"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let mut bytes = fs::read(&path).unwrap();
    bytes.push(b'\n');
    fs::write(&path, &bytes).unwrap();
    for action in [ChronologyAction::Save, ChronologyAction::Discard] {
        assert!(app.chronology_action(&draft.token, action).is_err());
    }
    assert_eq!(fs::read(path).unwrap(), bytes);
    let reopened = app.chronology_open().unwrap();
    assert_eq!(reopened.document, draft.document);
    assert_ne!(reopened.token, draft.token);
}

#[test]
fn dependencies_cycles_exceptions_and_parent_links_survive_rejected_deletion() {
    let mut a = event("a", Occurrence::Instant { at: exact(5) });
    let mut b = event("b", Occurrence::Instant { at: exact(5) });
    a.parent = Some("b".into());
    b.parent = Some("a".into());
    for (item, id) in [(&mut a, "b"), (&mut b, "a")] {
        item.relations.push(Relation {
            kind: RelationKind::CausedBy,
            event: id.into(),
            requires_precedence: true,
            exception: String::new(),
        });
    }
    let mut doc = Chronology {
        events: vec![a, b],
        ..Default::default()
    };
    let engine = ChronologyEngine::new(&doc).unwrap();
    assert_eq!(engine.overlap("a", "b").unwrap(), Overlap::Definite);
    let issues = engine.diagnostics();
    assert_eq!(issues.len(), 2);
    assert!(issues.iter().all(|i| i.severity == Severity::Contradiction));
    doc.events[0].relations[0].exception = "Time loop".into();
    let issues = ChronologyEngine::new(&doc).unwrap().diagnostics();
    assert_eq!(issues.len(), 2);
    assert!(issues.iter().any(|i| i.severity == Severity::Exception));
    assert!(issues.iter().any(|i| i.severity == Severity::Contradiction));

    let dir = tempfile::tempdir().unwrap();
    let (app, _) = Workspaces::open(dir.path()).unwrap();
    let path = dir.path().join("world").join(FILE);
    let bytes = serde_json::to_vec(&doc).unwrap();
    fs::write(&path, &bytes).unwrap();
    let initial = app.chronology_open().unwrap();
    let remove = ChronologyEdit::Remove {
        collection: Collection::Event,
        id: "a".into(),
    };
    assert!(app.chronology_edit(&initial.token, remove).is_err());
    assert_eq!(app.chronology_open().unwrap(), initial);
    assert_eq!(fs::read(path).unwrap(), bytes);
}

#[test]
fn new_article_reference_is_rechecked_before_publishing_a_recovered_draft() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _) = Workspaces::open(dir.path()).unwrap();
    app.save(
        loreforge_core::Article {
            id: "port".into(),
            body: "# Port".into(),
        },
        None,
    )
    .unwrap();
    let id = app.atlas_bind_article("port").unwrap();
    let mut linked = event("opening", Occurrence::Instant { at: exact(7) });
    linked.articles.push(id);
    let initial = app.chronology_open().unwrap();
    app.chronology_edit(
        &initial.token,
        ChronologyEdit::Event {
            event: Box::new(linked),
        },
    )
    .unwrap();
    drop(app);
    let path = dir.path().join("world/articles/port.md");
    let original = fs::read(&path).unwrap();
    fs::write(&path, "# Different port").unwrap();
    let (app, _) = Workspaces::open(dir.path()).unwrap();
    let draft = app.chronology_open().unwrap();
    assert!(app
        .chronology_action(&draft.token, ChronologyAction::Save)
        .unwrap_err()
        .contains("disappeared"));
    assert!(app.chronology_open().unwrap().dirty);
    assert!(!dir.path().join("world").join(FILE).exists());
    fs::write(path, original).unwrap();
    assert!(
        !app.chronology_action(&draft.token, ChronologyAction::Save)
            .unwrap()
            .dirty
    );
}
