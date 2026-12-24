//! Behaviour tests for the Final Fantasy Commander (FIC) lands: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Chocobo Camp: "This land enters tapped unless you control a legendary
/// creature."
#[test]
fn chocobo_camp_enters_tapped_without_a_legendary_creature() {
    for (yours, theirs, tapped) in [
        (BEAR_CUB, ISAMARU_HOUND_OF_KONDA, true),
        (ISAMARU_HOUND_OF_KONDA, BEAR_CUB, false),
        (WRECKING_BALL_ARM, BEAR_CUB, true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[yours])
            .battlefield(P1, &[theirs])
            .hand(P0, &[CHOCOBO_CAMP])
            .build();
        let s = play_land(&s, P0, &CHOCOBO_CAMP);
        assert_eq!(s.object(bf(&s, P0, &CHOCOBO_CAMP)).unwrap().tapped, tapped);
    }
}

fn tap_for_green(s: &GameState, camp: ObjectId) -> GameState {
    let i = s
        .abilities_of(camp)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate(s, P0, camp, i, vec![], Payment::default()).unwrap();
    assert!(s.stack.is_empty(), "a mana ability");
    s
}

/// Chocobo Camp: "{T}: Add {G}. When you next cast a Bird creature spell this
/// turn, it enters with an additional +1/+1 counter on it." Whatever the mana
/// is spent on; each tap counts; the next Bird only.
#[test]
fn chocobo_camp_strengthens_the_next_bird() {
    let s = Scenario::new()
        .battlefield(P0, &[CHOCOBO_CAMP, CHOCOBO_CAMP])
        .hand(P0, &[LLANOWAR_ELVES, STORM_CROW, STORM_CROW])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let camps = s.find_all_on_battlefield(P0, &CHOCOBO_CAMP);
    let s = tap_for_green(&s, camps[0]);
    assert_eq!(s.player(P0).mana_pool.total(), 7);
    let s = tap_for_green(&s, camps[1]);
    let plus_ones = |s: &GameState, id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    let s = resolve_stack(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    assert_eq!(plus_ones(&s, bf(&s, P0, &LLANOWAR_ELVES)), 0, "not a Bird");
    let s = resolve_stack(&cast(&s, P0, &STORM_CROW, vec![], Payment::from_pool()));
    let first = bf(&s, P0, &STORM_CROW);
    assert_eq!(plus_ones(&s, first), 2, "one for each tap");
    let s = resolve_stack(&cast(&s, P0, &STORM_CROW, vec![], Payment::from_pool()));
    let second = s
        .find_all_on_battlefield(P0, &STORM_CROW)
        .into_iter()
        .find(|id| *id != first)
        .unwrap();
    assert_eq!(plus_ones(&s, second), 0, "only the next one");
}

/// Chocobo Camp: "{2}{G}{G}, {T}: Create a 2/2 green Bird creature token with
/// "Whenever a land you control enters, this token gets +1/+0 until end of
/// turn.""
#[test]
fn chocobo_camp_hatches_a_bird() {
    let s = Scenario::new()
        .battlefield(P0, &[CHOCOBO_CAMP])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = use_ability(&s, P0, &CHOCOBO_CAMP, "Create a 2/2", vec![]).unwrap();
    let s = resolve_top(&s);
    let bird = s.creatures_controlled_by(P0)[0];
    assert_eq!(pt(&s, bird), (2, 2));
    assert!(s.characteristics(bird).unwrap().has_subtype("Bird"));
    let s = resolve_stack(&play_land(&s, P0, &FOREST));
    assert_eq!(pt(&s, bird), (3, 2));
}

/// Chocobo Camp tapped for the Bird itself: that spell is cast after the mana
/// ability resolved (rules 601.2g, 601.2i), so it's the next one. If that one
/// is countered, the next isn't strengthened.
#[test]
fn chocobo_camp_pays_for_the_bird_it_strengthens() {
    let s = Scenario::new()
        .battlefield(P0, &[CHOCOBO_CAMP, FOREST])
        .hand(P0, &[BIRDS_OF_PARADISE, BIRDS_OF_PARADISE])
        .build();
    let camp = bf(&s, P0, &CHOCOBO_CAMP);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &BIRDS_OF_PARADISE,
        vec![],
        Payment {
            mana_sources: vec![ManaSource::new(camp, 1, None)],
            ..Payment::default()
        },
    ));
    let bird = bf(&s, P0, &BIRDS_OF_PARADISE);
    assert_eq!(pt(&s, bird), (1, 2));
    let forest = bf(&s, P0, &FOREST);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &BIRDS_OF_PARADISE,
        vec![],
        Payment::tap(&[forest]),
    ));
    let second = s
        .find_all_on_battlefield(P0, &BIRDS_OF_PARADISE)
        .into_iter()
        .find(|id| *id != bird)
        .unwrap();
    assert_eq!(pt(&s, second), (0, 1));
}
