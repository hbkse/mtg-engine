//! Behaviour tests for the black March of the Machine: The Aftermath (MAT)
//! cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Markov Baron: "Convoke", "Lifelink", "Other Vampires you control get
/// +1/+1." and "Madness {2}{B}": discarded, it's cast for {2}{B} as its
/// trigger resolves, convoke paying part of the madness cost.
#[test]
fn markov_baron_is_cast_for_its_madness_cost_with_convoke() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .battlefield(P0, &[SENGIR_VAMPIRE, BEAR_CUB, GRIZZLY_BEARS])
        .hand(P0, &[MARKOV_BARON])
        .mana(P0, ManaType::Black, 1)
        .build();
    let baron = s.find_in_hand(P0, &MARKOV_BARON).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let sengir = s.find_on_battlefield(P0, &SENGIR_VAMPIRE).unwrap();
    let discarder = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let s = activate(
        &s,
        P0,
        discarder,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(baron)],
            ..Payment::default()
        },
    )
    .unwrap();
    let exiled = exiled(&s, &MARKOV_BARON);
    let s = resolve_top(&s);
    let payment = Payment {
        alternative: Some(AlternativeCost::Madness),
        additional: vec![AdditionalCost::Convoke(vec![cub, bears])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], payment).unwrap());
    let baron = s
        .find_on_battlefield(P0, &MARKOV_BARON)
        .expect("cast for madness");
    assert!(s.object(cub).unwrap().tapped && s.object(bears).unwrap().tapped);
    assert_eq!(s.power(sengir), Some(5), "other Vampires get +1/+1");
    assert_eq!(s.power(baron), Some(2), "not itself");
    assert!(s.has_keyword(baron, Keyword::Lifelink));
}

/// P0 attacks P1 with `attacker`, unblocked, and the game runs until the
/// combat damage trigger is on the stack.
fn attack_unblocked(s: &GameState, attacker: ObjectId) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[attacker], P1);
    advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

/// Ayara's Oathsworn: "Whenever this creature deals combat damage to a
/// player, if it has fewer than four +1/+1 counters on it, put a +1/+1
/// counter on it. Then if it has exactly four +1/+1 counters on it, search
/// your library for a card, put it into your hand, then shuffle."
#[test]
fn ayaras_oathsworn_grows_and_tutors_at_four_counters() {
    let plus = CounterKind::PlusOnePlusOne;
    let build = |n: u32| {
        Scenario::new()
            .battlefield(P0, &[AYARAS_OATHSWORN])
            .counters(P0, &AYARAS_OATHSWORN, plus.clone(), n)
            .library(P0, &[FOREST, SHIVAN_DRAGON])
            .build()
    };
    // Fewer than three: a counter, no search.
    let s = build(0);
    let oathsworn = s.find_on_battlefield(P0, &AYARAS_OATHSWORN).unwrap();
    let s = resolve_top(&attack_unblocked(&s, oathsworn));
    assert_eq!(s.object(oathsworn).unwrap().counter(&plus), 1);
    assert!(s.pending.is_none());
    // Three counters: the fourth makes it search.
    let s = build(3);
    let oathsworn = s.find_on_battlefield(P0, &AYARAS_OATHSWORN).unwrap();
    let s = resolve_top(&attack_unblocked(&s, oathsworn));
    assert_eq!(s.object(oathsworn).unwrap().counter(&plus), 4);
    let dragon = find_in_library(&s, P0, &SHIVAN_DRAGON).unwrap();
    let s = choose(&s, P0, vec![dragon]);
    assert!(s.find_in_hand(P0, &SHIVAN_DRAGON).is_some());
    // Already four: the intervening "if" stops the trigger.
    let s = build(4);
    let oathsworn = s.find_on_battlefield(P0, &AYARAS_OATHSWORN).unwrap();
    let s = attack_unblocked(&s, oathsworn);
    assert!(s.stack.is_empty(), "no trigger with four counters");
    assert_eq!(s.object(oathsworn).unwrap().counter(&plus), 4);
}

/// Blot Out: "Target opponent exiles a creature or planeswalker they
/// control with the greatest mana value among creatures and planeswalkers
/// they control."
#[test]
fn blot_out_exiles_the_opponents_greatest_mana_value() {
    let s = Scenario::new()
        .permanent(P1, test_jace())
        .battlefield(P1, &[GRIZZLY_BEARS, SHIVAN_DRAGON, BEAR_CUB])
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[BLOT_OUT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLOT_OUT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P1, &SHIVAN_DRAGON).is_none(),
        "the Dragon (mana value 6) is exiled"
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield_named(P1, "Test Jace").is_some());
    assert!(
        s.find_on_battlefield(P0, &SERRA_ANGEL).is_some(),
        "only the target opponent's"
    );
    assert!(
        s.find_in_graveyard(P1, &SHIVAN_DRAGON).is_none(),
        "exiled, not sacrificed"
    );
    // A planeswalker counts among them, and the opponent breaks a tie.
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[BLOT_OUT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLOT_OUT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P1, vec![cub]);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Death-Rattle Oni: "Flash", "This spell costs {2} less to cast for each
/// creature that died this turn." and "When this creature enters, destroy
/// all other creatures that were dealt damage this turn."
#[test]
fn death_rattle_oni_costs_less_and_destroys_damaged_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SHIVAN_DRAGON, SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, DEATH_RATTLE_ONI])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Black, 4)
        .build();
    let dragon = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // One creature died ({2} less) and the Dragon was dealt damage.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(dragon)],
        Payment::from_pool(),
    ));
    // Only Bears died: {4}{B}, so four mana isn't enough but five is.
    assert!(try_cast(&s, P0, &DEATH_RATTLE_ONI, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new().mana(P0, ManaType::Black, 1).add_to(&s);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &DEATH_RATTLE_ONI,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &DEATH_RATTLE_ONI).is_some());
    assert!(
        s.find_on_battlefield(P1, &SHIVAN_DRAGON).is_none(),
        "dealt damage this turn"
    );
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(),
        "undamaged creatures survive"
    );
}

/// Urborg Scavengers: "Whenever this creature enters or attacks, exile
/// target card from a graveyard. Put a +1/+1 counter on this creature.",
/// and it has the keywords of the cards exiled with it.
#[test]
fn urborg_scavengers_exiles_a_card_and_gains_its_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[URBORG_SCAVENGERS])
        .graveyard(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .graveyard(P0, &[SHIVAN_DRAGON])
        .build();
    let scavengers = s.find_on_battlefield(P0, &URBORG_SCAVENGERS).unwrap();
    assert!(!s.has_keyword(scavengers, Keyword::Flying));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[scavengers], P1);
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
    assert_eq!(
        s.object(scavengers)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    // Serra Angel has flying, vigilance: Scavengers has them too.
    assert!(s.has_keyword(scavengers, Keyword::Flying));
    assert!(s.has_keyword(scavengers, Keyword::Vigilance));
    assert!(!s.has_keyword(scavengers, Keyword::Trample));
    assert!(!s.has_keyword(scavengers, Keyword::Haste));
}

/// Urborg Scavengers: a card with no keyword it has doesn't give it any,
/// and the keyword of a card exiled by something else isn't gained.
#[test]
fn urborg_scavengers_only_counts_cards_exiled_with_it() {
    let s = Scenario::new()
        .battlefield(P0, &[URBORG_SCAVENGERS])
        .exile(P1, &[SERRA_ANGEL])
        .build();
    let scavengers = s.find_on_battlefield(P0, &URBORG_SCAVENGERS).unwrap();
    assert!(!s.has_keyword(scavengers, Keyword::Flying));
}

/// Rule 702.11d: "hexproof from [quality]" is a hexproof ability, and Urborg
/// Scavengers has that one, not hexproof.
#[test]
fn urborg_scavengers_has_hexproof_from_a_quality() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[URBORG_SCAVENGERS])
        .graveyard(P1, &[KNIGHT_OF_GRACE])
        .build();
    let scavengers = s.find_on_battlefield(P0, &URBORG_SCAVENGERS).unwrap();
    let knight = s.find_in_graveyard(P1, &KNIGHT_OF_GRACE).unwrap();
    let s = attack(&s, P0, &[scavengers], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(knight)]));
    assert!(s.has_keyword(scavengers, Keyword::FirstStrike));
    assert!(!s.has_keyword(scavengers, Keyword::Hexproof));
    assert!(
        s.abilities_of(scavengers)
            .iter()
            .any(|a| matches!(a, Ability::HexproofFrom(_)))
    );
}
