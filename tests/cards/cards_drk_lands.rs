//! Behaviour tests for the land The Dark (DRK) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// A creature with these keywords and no mana cost.
fn plain(name: &str, power: i32, toughness: i32, keywords: &[Keyword]) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &["Test"],
        power,
        toughness,
    )
    .with_keywords(keywords)
}

/// P0 attacks with two creatures blocked by P1's `Left` and `Right`; Sorrow's Path is
/// P0's.
fn two_blocks(left: &[Keyword], attackers: [&[Keyword]; 2]) -> (GameState, [ObjectId; 4]) {
    let s = Scenario::new()
        .battlefield(P0, &[SORROWS_PATH])
        .permanent(P0, plain("One", 3, 9, attackers[0]))
        .permanent(P0, plain("Two", 3, 9, attackers[1]))
        .permanent(P1, plain("Left", 1, 9, left))
        .permanent(P1, plain("Right", 1, 9, &[]))
        .build();
    let [one, two] = ["One", "Two"].map(|n| s.find_on_battlefield_named(P0, n).unwrap());
    let [l, r] = ["Left", "Right"].map(|n| s.find_on_battlefield_named(P1, n).unwrap());
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[one, two], P1));
    let s = try_declare_blocks(&s, P1, &[(l, one), (r, two)]).unwrap();
    (s, [one, two, l, r])
}

fn walk_the_path(s: &GameState, l: ObjectId, r: ObjectId) -> GameState {
    let path = s.find_on_battlefield(P0, &SORROWS_PATH).unwrap();
    let i = ability_index(s, path, "Choose two target");
    let targets = vec![Target::Object(l), Target::Object(r)];
    let s = activate(s, P0, path, i, targets, Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2, "it became tapped");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18);
    resolve_top(&s)
}

/// Sorrow's Path: the two blockers exchange the attackers they block, which
/// stay blocked; the land deals 2 damage to its controller and each
/// creature they control.
#[test]
fn sorrows_path_exchanges_blocks() {
    let (s, [one, two, l, r]) = two_blocks(&[], [&[], &[]]);
    let s = walk_the_path(&s, l, r);
    assert_eq!(s.object(l).unwrap().blocking, [two]);
    assert_eq!(s.object(r).unwrap().blocking, [one]);
    assert!(s.object(one).unwrap().blocked && s.object(two).unwrap().blocked);
    assert_eq!(s.object(one).unwrap().damage, 2);
    assert_eq!(s.object(l).unwrap().damage, 0);
}

/// Sorrow's Path does nothing if one of them couldn't block what the other
/// blocks (here, a creature with flying).
#[test]
fn sorrows_path_needs_both_to_be_able() {
    let (s, [one, two, l, r]) = two_blocks(&[Keyword::Reach], [&[Keyword::Flying], &[]]);
    let s = walk_the_path(&s, l, r);
    assert_eq!(s.object(l).unwrap().blocking, [one]);
    assert_eq!(s.object(r).unwrap().blocking, [two]);
}

#[test]
fn city_of_shadows_stores_what_it_takes() {
    let s = Scenario::new()
        .battlefield(P0, &[CITY_OF_SHADOWS, GRIZZLY_BEARS])
        .counters(
            P0,
            &CITY_OF_SHADOWS,
            CounterKind::Named("storage".into()),
            2,
        )
        .build();
    let city = bf(&s, P0, &CITY_OF_SHADOWS);
    let payment = Payment {
        additional: vec![AdditionalCost::Exile(bf(&s, P0, &GRIZZLY_BEARS))],
        ..Payment::default()
    };
    let stored = activate(
        &s,
        P0,
        city,
        ability_index(&s, city, "storage"),
        vec![],
        payment,
    );
    let stored = resolve_top(&stored.unwrap());
    let storage = CounterKind::Named("storage".into());
    assert_eq!(stored.object(city).unwrap().counter(&storage), 3);
    let s = act(&s, GameAction::activate(P0, city, 1).build());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}
