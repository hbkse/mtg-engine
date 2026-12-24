//! Behaviour tests for the blue Dragon's Maze (DGM) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn hidden_strings_taps_or_untaps_two_different_permanents() {
    let s = Scenario::new()
        .hand(P0, &[HIDDEN_STRINGS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // The two targets must differ.
    assert!(
        try_cast(
            &s,
            P0,
            &HIDDEN_STRINGS,
            vec![Target::Object(bears), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast(
        &s,
        P0,
        &HIDDEN_STRINGS,
        vec![Target::Object(bears), Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // First: tap or untap the Bears (tap = option 0), then the Angel (untap = 1).
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 1);
    assert!(s.object(bears).unwrap().tapped);
    assert!(!s.object(angel).unwrap().tapped);
}

// ----- Aetherling, Gatekeepers, auras and counters -----

/// Aetherling on P0's battlefield with plenty of blue mana; P0 holds a
/// Murder (and black mana) too.
fn aetherling_position() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[AETHERLING])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Blue, 6)
        .mana(P0, ManaType::Black, 3)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND; 8])
        .library(P1, &[ISLAND; 8])
        .build();
    let me = s.find_on_battlefield(P0, &AETHERLING).unwrap();
    (s, me)
}

#[test]
fn aetherling_blinks_and_returns_at_the_next_end_step() {
    let (s, me) = aetherling_position();
    let i = ability_index(&s, me, "Exile this creature");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &AETHERLING).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).is_some_and(|o| o.card.name == "Aetherling"))
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    // The delayed trigger is on the stack or has resolved.
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.find_on_battlefield(P0, &AETHERLING).is_some());
}

#[test]
fn aetherling_does_not_return_if_it_left_in_response() {
    let (s, me) = aetherling_position();
    let i = ability_index(&s, me, "Exile this creature");
    let s = activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap();
    // In response it dies.
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(me)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &AETHERLING).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &AETHERLING).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.find_on_battlefield(P0, &AETHERLING).is_none());
    assert!(s.find_in_graveyard(P0, &AETHERLING).is_some());
}

/// Whether P1's Grizzly Bears may block Aetherling, after `unblockable` was
/// (or wasn't) activated.
fn bears_can_block_aetherling(unblockable: bool) -> bool {
    let (mut s, me) = aetherling_position();
    if unblockable {
        let i = ability_index(&s, me, "can't be blocked");
        s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    }
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[me], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    try_declare_blocks(&s, P1, &[(theirs, me)]).is_ok()
}

#[test]
fn aetherling_becomes_unblockable_and_shifts_power_and_toughness() {
    assert!(bears_can_block_aetherling(false));
    assert!(!bears_can_block_aetherling(true));
    // +1/-1 and -1/+1.
    let (s, me) = aetherling_position();
    let up = ability_index(&s, me, "+1/-1");
    let down = ability_index(&s, me, "-1/+1");
    let s = resolve_top(&activate(&s, P0, me, up, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(me), s.toughness(me)), (Some(5), Some(4)));
    let s = resolve_top(&activate(&s, P0, me, down, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(me), s.toughness(me)), (Some(4), Some(5)));
}

#[test]
fn maze_glider_gives_flying_to_your_multicolored_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[MAZE_GLIDER, GHOR_CLAN_RAMPAGER, GRIZZLY_BEARS])
        .battlefield(P1, &[GHOR_CLAN_RAMPAGER])
        .build();
    let id = |p: PlayerId, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    assert!(s.has_keyword(id(P0, &MAZE_GLIDER), Keyword::Flying));
    assert!(s.has_keyword(id(P0, &GHOR_CLAN_RAMPAGER), Keyword::Flying));
    assert!(!s.has_keyword(id(P0, &GRIZZLY_BEARS), Keyword::Flying));
    assert!(!s.has_keyword(id(P1, &GHOR_CLAN_RAMPAGER), Keyword::Flying));
}

/// P1 casts Grizzly Bears with `spare` extra mana; P0 answers with Mindstatic
/// and the pay decision is pending for P1.
fn mindstatic_on_bears(spare: u32) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .mana(P1, ManaType::Colorless, spare)
        .hand(P0, &[MINDSTATIC])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &MINDSTATIC,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    resolve_top(&s)
}

#[test]
fn mindstatic_counters_unless_its_controller_pays_six() {
    let s = mindstatic_on_bears(6);
    let paid = pay(&s, P1, Some(Payment::from_pool()));
    assert_eq!(paid.stack.len(), 1, "the Bears are still on the stack");
    let declined = pay(&s, P1, None);
    assert!(declined.stack.is_empty());
    assert!(declined.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    // Five spare mana can't pay {6}.
    let s = mindstatic_on_bears(5);
    assert!(
        apply(
            &s,
            GameAction::PayCost {
                player: P1,
                payment: Some(Payment::from_pool())
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn murmuring_phantasm_has_defender() {
    let s = Scenario::new()
        .battlefield(P0, &[MURMURING_PHANTASM])
        .build();
    let me = s.find_on_battlefield(P0, &MURMURING_PHANTASM).unwrap();
    assert!(s.has_keyword(me, Keyword::Defender));
    assert_eq!((s.power(me), s.toughness(me)), (Some(0), Some(5)));
}

/// Casts Opal Lake Gatekeepers with `gates` in play; the Gatekeepers' trigger
/// asks whether to draw.
fn opal_lake_with(gates: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[OPAL_LAKE_GATEKEEPERS])
        .mana(P0, ManaType::Blue, 4)
        .battlefield(P0, gates)
        .library(P0, &[ISLAND; 5])
        .build();
    resolve_top(&cast(
        &s,
        P0,
        &OPAL_LAKE_GATEKEEPERS,
        vec![],
        Payment::from_pool(),
    ))
}

#[test]
fn opal_lake_gatekeepers_may_draw_with_two_gates() {
    let s = opal_lake_with(&[AZORIUS_GUILDGATE, BOROS_GUILDGATE]);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })) || !s.stack.is_empty());
    let s = if s.pending.is_some() {
        s
    } else {
        resolve_top(&s)
    };
    let hand = s.player(P0).hand.len();
    let yes = option(&s, P0, 1);
    assert_eq!(yes.player(P0).hand.len(), hand + 1);
    let no = option(&s, P0, 0);
    assert_eq!(no.player(P0).hand.len(), hand);
    // One Gate: no trigger.
    let s = opal_lake_with(&[AZORIUS_GUILDGATE]);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Runner's Bane cast on P0's Grizzly Bears (and resolved).
fn runners_bane_on_bears() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, &[RUNNERS_BANE, GIANT_GROWTH])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[GRIZZLY_BEARS, GHOR_CLAN_RAMPAGER])
        .library(P0, &[ISLAND; 8])
        .unknown_library(P1, 8)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Power 4 can't be enchanted.
    let big = s.find_on_battlefield(P0, &GHOR_CLAN_RAMPAGER).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RUNNERS_BANE,
            vec![Target::Object(big)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUNNERS_BANE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_stack(&s);
    (s, bears)
}

#[test]
fn runners_bane_taps_and_keeps_the_creature_tapped() {
    let (s, bears) = runners_bane_on_bears();
    assert!(s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.object(bears).unwrap().tapped, "doesn't untap");
}

#[test]
fn runners_bane_falls_off_when_power_reaches_four() {
    let (s, bears) = runners_bane_on_bears();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &RUNNERS_BANE).is_some());
}

/// Uncovered Clues with this library (top first): the choice among the top
/// four.
fn clues_choice(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[UNCOVERED_CLUES])
        .mana(P0, ManaType::Blue, 3)
        .library(P0, library)
        .build();
    resolve_top(&cast(
        &s,
        P0,
        &UNCOVERED_CLUES,
        vec![],
        Payment::from_pool(),
    ))
}

#[test]
fn uncovered_clues_takes_up_to_two_instants_or_sorceries_from_the_top_four() {
    let lib = [SHOCK, FOREST, DIVINATION, LIGHTNING_BOLT, MURDER, ISLAND];
    let s = clues_choice(&lib);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { .. },
            ..
        })
    ));
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let div = find_in_library(&s, P0, &DIVINATION).unwrap();
    let s2 = choose(&s, P0, vec![shock, div]);
    let hand = &s2.player(P0).hand;
    assert_eq!(hand.len(), 2);
    // The Forest went to the bottom; Lightning Bolt (fifth from the top)
    // wasn't looked at and stays.
    assert!(find_in_library(&s2, P0, &LIGHTNING_BOLT).is_some());
    // A third card can't be taken.
    let bolt_forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![shock, div, bolt_forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Trait Doctoring: a color word or a basic land type, until end of turn:
/// a Swamp is an Island this turn, a Swamp again the next.
#[test]
fn trait_doctoring_changes_text_until_end_of_turn() {
    let s = Scenario::new()
        .hand(P0, &[TRAIT_DOCTORING])
        .battlefield(P1, &[SWAMP])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let swamp = s.find_on_battlefield(P1, &SWAMP).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRAIT_DOCTORING,
        vec![Target::Object(swamp)],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChangeText { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a text change choice, got {:?}", s.pending);
    };
    assert_eq!(options.len(), 40, "color words or basic land types");
    let i = options
        .iter()
        .position(|o| {
            *o == (
                mtg_engine::effect::TextWord::BasicLandType("Swamp".into()),
                mtg_engine::effect::TextWord::BasicLandType("Island".into()),
            )
        })
        .unwrap();
    let s = option(&s, P0, i);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert_eq!(
        s.characteristics(swamp).unwrap().subtypes,
        vec!["Island".to_string()]
    );
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(
        s.characteristics(swamp).unwrap().subtypes,
        vec!["Swamp".to_string()]
    );
}
