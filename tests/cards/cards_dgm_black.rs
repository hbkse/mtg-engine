//! Behaviour tests for the black Dragon's Maze (DGM) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Unleash (rule 702.98) -----

/// Casts `card` from P0's hand (ample black and red mana) and answers its
/// unleash choice: `true` has it enter with a +1/+1 counter. P1 has a
/// Grizzly Bears, and both libraries are full for the turn change.
fn unleash_card(card: &OracleId, counter: bool) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Red, 6)
        .library(P0, &[MOUNTAIN; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let s = resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()));
    assert!(
        matches!(
            s.pending,
            Some(Decision::EnterChoice {
                kind: EnterChoiceKind::Unleash,
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let s = option(&s, P0, counter as usize);
    let me = s.permanents().find(|o| o.controller == P0).unwrap().id;
    (s, me)
}

/// Whether `me` can block P1's attacking Grizzly Bears on P1's turn.
fn unleashed_can_block(s: &GameState, me: ObjectId) -> bool {
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    apply(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: me,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

#[test]
fn rakdos_drake_flies_and_unleashes() {
    let (s, me) = unleash_card(&RAKDOS_DRAKE, true);
    assert!(s.has_keyword(me, Keyword::Flying));
    assert_eq!((s.power(me), s.toughness(me)), (Some(2), Some(3)));
    assert!(!unleashed_can_block(&s, me));
    let (s, me) = unleash_card(&RAKDOS_DRAKE, false);
    assert!(unleashed_can_block(&s, me));
}

// ----- Multicolored lords, Gatekeepers, drain and the rest -----

#[test]
fn bane_alley_blackguard_is_a_one_three() {
    let s = Scenario::new()
        .battlefield(P0, &[BANE_ALLEY_BLACKGUARD])
        .build();
    let me = s.find_on_battlefield(P0, &BANE_ALLEY_BLACKGUARD).unwrap();
    assert_eq!((s.power(me), s.toughness(me)), (Some(1), Some(3)));
}

#[test]
fn blood_scrivener_replaces_a_draw_on_an_empty_hand() {
    // Opt: scry 1, then draw a card, from an empty hand.
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_SCRIVENER])
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[FOREST; 6])
        .build();
    let s = resolve_stack(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        resolve_stack(&keep_all(&s))
    } else {
        s
    };
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn blood_scrivener_does_nothing_with_cards_in_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_SCRIVENER])
        .hand(P0, &[OPT, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[FOREST; 6])
        .build();
    let s = resolve_stack(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        resolve_stack(&keep_all(&s))
    } else {
        s
    };
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn blood_scrivener_draws_three_for_a_two_card_draw_on_an_empty_hand() {
    // Divination leaves the hand empty; only its first card is replaced.
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_SCRIVENER])
        .hand(P0, &[DIVINATION])
        .mana(P0, ManaType::Blue, 3)
        .library(P0, &[FOREST; 6])
        .build();
    let s = resolve_stack(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn two_blood_scriveners_stack_their_replacements() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_SCRIVENER, BLOOD_SCRIVENER])
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[FOREST; 6])
        .build();
    let s = resolve_stack(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        resolve_stack(&keep_all(&s))
    } else {
        s
    };
    // Draw two and lose 1, then the first of those draws is replaced again.
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).life, 18);
}

#[test]
fn crypt_incursion_exiles_creature_cards_and_gains_three_each() {
    let s = Scenario::new()
        .hand(P0, &[CRYPT_INCURSION])
        .mana(P0, ManaType::Black, 3)
        .graveyard(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, SHOCK])
        .graveyard(P0, &[LLANOWAR_ELVES])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRYPT_INCURSION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 26);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
    // An empty graveyard gains nothing.
    let s = Scenario::new()
        .hand(P0, &[CRYPT_INCURSION])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRYPT_INCURSION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn fatal_fumes_gives_minus_four_minus_two() {
    let s = Scenario::new()
        .hand(P0, &[FATAL_FUMES])
        .mana(P0, ManaType::Black, 4)
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FATAL_FUMES,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    // Hill Giant 3/3 becomes -1/1, still alive; Serra Angel untouched.
    assert_eq!(s.toughness(giant), Some(1));
    assert_eq!(s.power(giant), Some(-1));
    assert_eq!(s.toughness(angel), Some(4));
}

#[test]
fn fatal_fumes_kills_a_two_toughness_creature() {
    let s = Scenario::new()
        .hand(P0, &[FATAL_FUMES])
        .mana(P0, ManaType::Black, 4)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FATAL_FUMES,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn hired_torturer_drains_two_and_reveals_a_random_card() {
    let s = Scenario::new()
        .battlefield(P0, &[HIRED_TORTURER])
        .hand(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let me = s.find_on_battlefield(P0, &HIRED_TORTURER).unwrap();
    assert!(s.has_keyword(me, Keyword::Defender));
    let i = ability_index(&s, me, "loses 2 life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l == "Serra Angel is revealed")
    );
    // An empty hand: just the life loss.
    let s = Scenario::new()
        .battlefield(P0, &[HIRED_TORTURER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let me = s.find_on_battlefield(P0, &HIRED_TORTURER).unwrap();
    let i = ability_index(&s, me, "loses 2 life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn maze_abomination_gives_deathtouch_to_your_multicolored_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[MAZE_ABOMINATION, GHOR_CLAN_RAMPAGER, GRIZZLY_BEARS])
        .battlefield(P1, &[GHOR_CLAN_RAMPAGER])
        .build();
    let id = |p: PlayerId, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    assert!(s.has_keyword(id(P0, &MAZE_ABOMINATION), Keyword::Deathtouch));
    assert!(s.has_keyword(id(P0, &GHOR_CLAN_RAMPAGER), Keyword::Deathtouch));
    assert!(!s.has_keyword(id(P0, &GRIZZLY_BEARS), Keyword::Deathtouch));
    assert!(!s.has_keyword(id(P1, &GHOR_CLAN_RAMPAGER), Keyword::Deathtouch));
}

#[test]
fn pontiff_of_blight_gives_other_creatures_extort_and_each_instance_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[PONTIFF_OF_BLIGHT, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment {
            pool: Some(vec![0]),
            ..Payment::default()
        },
    );
    // Pontiff's own extort and one for each other creature, above the spell.
    assert_eq!(s.stack.len(), 4);
    let mut s = s;
    for _ in 0..3 {
        s = resolve_top(&s);
        s = pay(&s, P0, Some(Payment::from_pool()));
    }
    // Then the Shock.
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn sinister_possession_costs_the_controller_two_when_it_attacks_or_blocks() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P1, &SINISTER_POSSESSION, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[bears], P1));
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 20);
    // Blocking.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .attached(P0, &SINISTER_POSSESSION, P1, &SAVANNAH_LIONS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = resolve_top(&block(&s, P1, lions, bears));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

/// Casts Ubul Sar Gatekeepers with `gates` in play, targeting P1's Serra
/// Angel when the trigger asks.
fn ubul_sar_with(gates: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[UBUL_SAR_GATEKEEPERS])
        .mana(P0, ManaType::Black, 4)
        .battlefield(P0, gates)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &UBUL_SAR_GATEKEEPERS,
        vec![],
        Payment::from_pool(),
    ));
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    }
    resolve_stack(&s)
}

#[test]
fn ubul_sar_gatekeepers_shrinks_a_creature_with_two_gates() {
    let s = ubul_sar_with(&[AZORIUS_GUILDGATE, BOROS_GUILDGATE]);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));
    let s = ubul_sar_with(&[AZORIUS_GUILDGATE]);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(4), Some(4)));
}
