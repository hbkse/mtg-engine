//! Behaviour tests for the colorless Time Spiral "Timeshifted" (TSB) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Claws of Gix: costs {0}; "{1}, Sacrifice a permanent: You gain 1 life."
#[test]
fn claws_of_gix_trades_permanents_for_life() {
    let s = Scenario::new()
        .hand(P0, &[CLAWS_OF_GIX])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&cast(&s, P0, &CLAWS_OF_GIX, vec![], Payment::from_pool()));
    let claws = bf(&s, P0, &CLAWS_OF_GIX);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, claws, "gain 1 life");
    let s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            claws,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 21);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Mindless Automaton: enters with two +1/+1 counters; "{1}, Discard a card:
/// +1/+1 counter"; "Remove two +1/+1 counters: Draw a card."
#[test]
fn mindless_automaton_trades_counters_and_cards() {
    let s = Scenario::new()
        .hand(P0, &[MINDLESS_AUTOMATON, FOREST])
        .mana(P0, ManaType::Colorless, 5)
        .library(P0, &[ISLAND; 3])
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &MINDLESS_AUTOMATON,
        vec![],
        Payment::from_pool(),
    ));
    let auto = bf(&s, P0, &MINDLESS_AUTOMATON);
    assert_eq!((s.power(auto), s.toughness(auto)), (Some(2), Some(2)));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let feed = ability_index(&s, auto, "Discard a card");
    let draw = ability_index(&s, auto, "Draw a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            auto,
            feed,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.power(auto), Some(3));
    let s = resolve_top(&activate(&s, P0, auto, draw, vec![], Payment::default()).unwrap());
    assert_eq!(s.power(auto), Some(1));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Mirari: whenever you cast an instant or sorcery spell, you may pay {3}; if
/// you do, copy it (with new targets if you like).
#[test]
fn mirari_copies_spells_for_three() {
    let run = |pay_it: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[MIRARI])
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let s = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = if pay_it {
            pay(&s, P0, Some(Payment::from_pool()))
        } else {
            pay(&s, P0, None)
        };
        let mut s = s;
        for _ in 0..8 {
            if s.stack.is_empty() && s.pending.is_none() {
                break;
            }
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::NewTargets { .. },
                    ..
                }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
                _ => resolve_top(&s),
            };
        }
        s.player(P1).life
    };
    assert_eq!(run(true), 16, "the spell and its copy");
    assert_eq!(run(false), 18);
}

/// Serrated Arrows: enters with three arrowhead counters; "{T}, Remove an
/// arrowhead counter: Put a -1/-1 counter on target creature"; sacrificed at
/// upkeep when it has none.
#[test]
fn serrated_arrows_shoots_three_times_then_goes() {
    let s = Scenario::new()
        .hand(P0, &[SERRATED_ARROWS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SERRATED_ARROWS,
        vec![],
        Payment::from_pool(),
    ));
    let arrows = bf(&s, P0, &SERRATED_ARROWS);
    let arrowhead = CounterKind::Named("arrowhead".into());
    assert_eq!(s.object(arrows).unwrap().counter(&arrowhead), 3);
    // It entered this turn, so the shots come from a Scenario copy.
    let s = Scenario::new()
        .battlefield(P0, &[SERRATED_ARROWS])
        .counters(P0, &SERRATED_ARROWS, arrowhead.clone(), 1)
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let arrows = bf(&s, P0, &SERRATED_ARROWS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, arrows, "Put a -1/-1 counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            arrows,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(2), Some(2)));
    assert_eq!(s.object(arrows).unwrap().counter(&arrowhead), 0);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &SERRATED_ARROWS).is_some());
}

/// War Barge: "{3}: Target creature gains islandwalk until end of turn. When
/// this artifact leaves the battlefield this turn, destroy that creature."
#[test]
fn war_barge_dooms_the_creature_if_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[WAR_BARGE, GRIZZLY_BEARS])
        .hand(P0, &[KROSAN_GRIP])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 3)
        .build();
    let barge = bf(&s, P0, &WAR_BARGE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, barge, "gains islandwalk");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            barge,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Islandwalk));
    let s = settle(&cast(
        &s,
        P0,
        &KROSAN_GRIP,
        vec![Target::Object(barge)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &WAR_BARGE).is_some());
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "destroyed"
    );
}

// ----- Dodecapod -----

/// An opponent's Mind Rot makes P1 discard Dodecapod (and another card):
/// Dodecapod enters with two +1/+1 counters; it was still discarded, so
/// Megrim deals its 2 damage for each discard (rulings).
#[test]
fn dodecapod_enters_with_counters_when_an_opponent_makes_you_discard_it() {
    let s = Scenario::new()
        .battlefield(P0, &[MEGRIM])
        .hand(P0, &[MIND_ROT])
        .mana(P0, ManaType::Black, 3)
        .hand(P1, &[DODECAPOD, FOREST])
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &MIND_ROT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let pod = s
        .find_on_battlefield(P1, &DODECAPOD)
        .expect("onto the battlefield");
    assert_eq!(
        s.object(pod)
            .unwrap()
            .counters
            .get(&CounterKind::PlusOnePlusOne),
        Some(&2)
    );
    assert_eq!((s.power(pod), s.toughness(pod)), (Some(5), Some(5)));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert_eq!(s.player(P1).life, 16, "Megrim: two discards");
}

/// Discarded to its owner's own effect (or hand size), it goes to the
/// graveyard.
#[test]
fn dodecapod_discarded_by_its_owner_goes_to_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[MIND_ROT, DODECAPOD])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &MIND_ROT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &DODECAPOD).is_some());
}
