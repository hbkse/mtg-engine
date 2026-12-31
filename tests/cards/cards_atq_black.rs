//! Behaviour tests for the black Antiquities (ATQ) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Sol Ring ({T}) and Triskelion (no {T}) for `P1`, watched by `watcher`.
fn watched(watcher: OracleId) -> Scenario {
    Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[watcher])
        .battlefield(P1, &[TRISKELION, SOL_RING])
        .counters(P1, &TRISKELION, CounterKind::PlusOnePlusOne, 3)
}

#[test]
fn haunting_wind_watches_artifacts_tap_and_be_activated() {
    let s = watched(HAUNTING_WIND).build();
    let on = |c: &OracleId| s.find_on_battlefield(P1, c).unwrap();
    // {T}: Add {C}{C}: once, for becoming tapped.
    let ring = activate_for_mana(
        &s,
        P1,
        on(&SOL_RING),
        0,
        Payment::default(),
        ManaType::Colorless,
    );
    let ring = ring.unwrap();
    assert_eq!(ring.stack.len(), 1);
    assert_eq!(resolve_stack(&ring).player(P1).life, 19);
    // Remove a +1/+1 counter: an ability without {T}.
    let trisk = on(&TRISKELION);
    let i = ability_index(&s, trisk, "Remove a +1/+1");
    let shot = activate(
        &s,
        P1,
        trisk,
        i,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(shot.stack.len(), 2);
    let s = resolve_stack(&shot);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
}

#[test]
fn haunting_wind_watches_an_artifact_sacrificed_for_its_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[HAUNTING_WIND])
        .permanent(
            P0,
            CardDefinition::artifact(OracleId::new("test-bauble"), "Test Bauble", "{0}")
                .with_ability(
                    Ability::activated(vec![Cost::SacrificeThis], vec![], Effect::gain_life(3))
                        .with_text("Sacrifice this artifact: You gain 3 life."),
                ),
        )
        .build();
    let bauble = s
        .find_on_battlefield(P0, &OracleId::new("test-bauble"))
        .unwrap();
    let s = activate(&s, P0, bauble, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2);
    assert_eq!(resolve_top(&s).player(P0).life, 19);
}

#[test]
fn artifact_possession_watches_the_enchanted_artifact_only() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[TRISKELION, SOL_RING])
        .attached(P0, &ARTIFACT_POSSESSION, P1, &SOL_RING)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let trisk = s.find_on_battlefield(P1, &TRISKELION).unwrap();
    let i = ability_index(&s, trisk, "Remove a +1/+1");
    let shot = activate(
        &s,
        P1,
        trisk,
        i,
        vec![Target::Player(P0)],
        Payment::default(),
    );
    assert!(shot.is_err() || shot.unwrap().stack.len() == 1);
    let s = activate_for_mana(&s, P1, ring, 0, Payment::default(), ManaType::Colorless).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_stack(&s).player(P1).life, 18);
}

/// Once the costs are paid (602.2b) it's no longer the enchanted artifact, as
/// Illusionist's Bracers' ruling says of the equipped creature.
#[test]
fn artifact_possession_misses_an_artifact_sacrificed_for_its_ability() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[BOTTLE_GNOMES])
        .attached(P0, &ARTIFACT_POSSESSION, P1, &BOTTLE_GNOMES)
        .build();
    let g = s.find_on_battlefield(P1, &BOTTLE_GNOMES).unwrap();
    let s = activate(&s, P1, g, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_stack(&s).player(P1).life, 23);
}

#[test]
fn haunting_wind_watches_mana_abilities_without_a_tap_symbol() {
    let bauble =
        CardDefinition::artifact(OracleId::new("test-petal"), "Petal", "{0}").with_ability(
            Ability::mana_ability(vec![Cost::SacrificeThis], Effect::add_mana(ManaType::Red)),
        );
    let s = Scenario::new()
        .battlefield(P0, &[HAUNTING_WIND])
        .permanent(P0, bauble)
        .hand(P0, &[SHOCK])
        .build();
    let b = s.find_on_battlefield_named(P0, "Petal").unwrap();
    let payment = Payment {
        mana_sources: vec![ManaSource::new(b, 0, None)],
        ..Payment::default()
    };
    let s = cast(&s, P0, &SHOCK, vec![Target::Player(P1)], payment);
    assert_eq!(s.stack.len(), 2);
    assert_eq!(resolve_top(&s).player(P0).life, 19);
}
