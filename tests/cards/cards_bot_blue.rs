//! Behaviour tests for the blue Transformers (BOT) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Jetfire, Ingenious Scientist: at least one counter, from any artifacts of
/// yours; the player gets that much {C}, which won't cast a nonartifact
/// spell. It uses the stack: it targets (605.1a).
#[test]
fn jetfire_turns_counters_into_colorless_mana() {
    let jetfire = JETFIRE_INGENIOUS_SCIENTIST_JETFIRE_AIR_GUARDIAN;
    let s = Scenario::new()
        .battlefield(P0, &[jetfire.clone(), MEMNITE])
        .counters(P0, &jetfire, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &MEMNITE, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[BRONZE_SABLE, FROGMITE])
        .card_in_hand(
            P0,
            CardDefinition::creature(OracleId::new("test-ape"), "Test Ape", "{1}", &["Ape"], 1, 1),
        )
        .build();
    let (id, memnite) = (bf(&s, P0, &jetfire), bf(&s, P0, &MEMNITE));
    let i = ability_index(&s, id, "Target player adds");
    let remove = |from: Vec<(ObjectId, u32)>, x| {
        let counters = from
            .into_iter()
            .map(|(id, n)| (id, CounterKind::PlusOnePlusOne, n))
            .collect();
        activate_x(
            &s,
            P0,
            id,
            i,
            vec![Target::Player(P0)],
            Payment {
                additional: vec![AdditionalCost::RemoveCountersOfKind(counters)],
                ..Payment::default()
            },
            x,
        )
    };
    assert!(remove(vec![], 0).is_err(), "one or more");
    let paid = remove(vec![(id, 1), (memnite, 1)], 2).unwrap();
    assert_eq!((plus(&paid, id), plus(&paid, memnite)), (0, 1));
    assert_eq!(paid.stack.len(), 1);
    let s = resolve_top(&paid);
    assert_eq!(face_name(&s, id), "Jetfire, Air Guardian");
    let ape = s.find_in_hand_named(P0, "Test Ape").unwrap();
    assert!(cast_from(&s, P0, ape, vec![], Payment::from_pool()).is_err());
    let s = play(&s, P0, &BRONZE_SABLE, vec![]);
    bf(&s, P0, &BRONZE_SABLE);
}

/// Jetfire, Air Guardian: it converts, then adapts: no counters if it has
/// some already.
#[test]
fn jetfire_converts_then_adapts() {
    let jetfire = JETFIRE_INGENIOUS_SCIENTIST_JETFIRE_AIR_GUARDIAN;
    let scene = || {
        Scenario::new()
            .battlefield_transformed(P0, std::slice::from_ref(&jetfire))
            .mana(P0, ManaType::Blue, 3)
    };
    let adapt = |s: GameState| {
        let id = bf(&s, P0, &jetfire);
        let s = resolve_top(&use_ability(&s, P0, &jetfire, "adapt 3", vec![]).unwrap());
        assert_eq!(face_name(&s, id), "Jetfire, Ingenious Scientist");
        plus(&s, id)
    };
    assert_eq!(adapt(scene().build()), 3);
    let one = scene().counters(P0, &jetfire, CounterKind::PlusOnePlusOne, 1);
    assert_eq!(adapt(one.build()), 1);
}
