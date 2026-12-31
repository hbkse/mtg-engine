//! Behaviour tests for the blue Hour of Devastation (HOU) cards, each
//! checked against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves everything on the stack, stopping at a pending decision.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn cycle(s: &GameState, player: PlayerId, card: ObjectId) -> GameState {
    let i = ability_index(s, card, "Cycling");
    settle(&activate(s, player, card, i, vec![], Payment::from_pool()).unwrap())
}

fn desert() -> CardDefinition {
    CardDefinition::land(OracleId::new("hou-u-desert"), "Test Desert").with_subtypes(&["Desert"])
}

fn cant_declare(s: &GameState, player: PlayerId, attackers: &[ObjectId]) -> bool {
    apply(
        s,
        GameAction::declare_attackers(
            player,
            attackers
                .iter()
                .map(|a| AttackDeclaration {
                    attacker: *a,
                    target: AttackTarget::Player(if player == P0 { P1 } else { P0 }),
                })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

// ----- Aerial Guide ------------------------------------------------------------------------

/// Aerial Guide: "Whenever this creature attacks, another target attacking
/// creature gains flying until end of turn."
#[test]
fn aerial_guide_gives_another_attacker_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[AERIAL_GUIDE, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let guide = s.find_on_battlefield(P0, &AERIAL_GUIDE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[guide, bears], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    for bad in [guide, lions] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "another attacking creature only"
        );
    }
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(!s.has_keyword(lions, Keyword::Flying));
}

// ----- Aven Reedstalker --------------------------------------------------------------------

#[test]
fn aven_reedstalker_has_flash_and_flying() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[AVEN_REEDSTALKER])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &AVEN_REEDSTALKER,
        vec![],
        Payment::from_pool(),
    ));
    let id = s.find_on_battlefield(P0, &AVEN_REEDSTALKER).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
}

// ----- Countervailing Winds ----------------------------------------------------------------

/// Countervailing Winds: counter unless its controller pays {1} for each
/// card in your graveyard.
#[test]
fn countervailing_winds_counters_unless_they_pay_per_card() {
    for pays in [false, true] {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P0, &[COUNTERVAILING_WINDS])
            .hand(P1, &[LIGHTNING_BOLT])
            .graveyard(P0, &[FOREST, MOUNTAIN])
            .mana(P0, ManaType::Blue, 3)
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Colorless, 2)
            .build();
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let bolt = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = cast(
            &s,
            P0,
            &COUNTERVAILING_WINDS,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = pay(&s, P1, pays.then(Payment::from_pool));
        let s = settle(&s);
        assert_eq!(s.player(P0).life, if pays { 17 } else { 20 });
    }
}

#[test]
fn countervailing_winds_cycles() {
    let s = Scenario::new()
        .hand(P0, &[COUNTERVAILING_WINDS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &COUNTERVAILING_WINDS).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Cunning Survivor --------------------------------------------------------------------

#[test]
fn cunning_survivor_grows_and_cant_be_blocked_when_you_cycle() {
    let s = Scenario::new()
        .battlefield(P0, &[CUNNING_SURVIVOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[WINGED_SHEPHERD])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let survivor = s.find_on_battlefield(P0, &CUNNING_SURVIVOR).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &WINGED_SHEPHERD).unwrap();
    let s = cycle(&s, P0, card);
    assert_eq!(stats(&s, survivor), (Some(2), Some(3)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[survivor], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: survivor
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Fraying Sanity ----------------------------------------------------------------------

/// Fraying Sanity: at each end step, enchanted player mills X cards, X the
/// number of cards put into their graveyard from anywhere this turn.
#[test]
fn fraying_sanity_mills_as_many_as_hit_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[FRAYING_SANITY, MURDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &FRAYING_SANITY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).graveyard.len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert_eq!(s.player(P1).graveyard.len(), 2, "one milled for the Bears");
    assert_eq!(s.player(P1).library.len(), 9);
    assert_eq!(s.player(P0).library.len(), 10, "only the enchanted player");
}

// ----- Hour of Eternity --------------------------------------------------------------------

/// Hour of Eternity: exile X target creature cards from your graveyard;
/// for each, a token copy that's a 4/4 black Zombie (instead of its types).
#[test]
fn hour_of_eternity_makes_four_four_zombie_copies() {
    let s = Scenario::new()
        .hand(P0, &[HOUR_OF_ETERNITY])
        .graveyard(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, FOREST])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, s.find_in_hand(P0, &HOUR_OF_ETERNITY).unwrap())
                .targets(vec![Target::Object(forest), Target::Object(bears)])
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature card only"
    );
    let s = settle(&cast_x(
        &s,
        P0,
        &HOUR_OF_ETERNITY,
        vec![Target::Object(bears), Target::Object(lions)],
        2,
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_none());
    let tokens: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 2);
    for t in tokens {
        assert_eq!(stats(&s, t), (Some(4), Some(4)));
        let c = s.characteristics(t).unwrap();
        assert_eq!(c.colors, vec![Color::Black]);
        assert_eq!(c.subtypes, vec!["Zombie".to_string()]);
    }
}

// ----- Imaginary Threats -------------------------------------------------------------------

/// Imaginary Threats: creatures target opponent controls attack this turn
/// if able; during that player's next untap step they don't untap.
#[test]
fn imaginary_threats_forces_attacks_and_freezes_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[IMAGINARY_THREATS])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &IMAGINARY_THREATS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(cant_declare(&s, P1, &[]), "must attack");
    assert!(cant_declare(&s, P1, &[bears]), "every creature must attack");
    let s = attack(&s, P1, &[bears, lions], P0);
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Draw);
    assert!(s.object(bears).unwrap().tapped, "didn't untap");
    assert!(s.object(lions).unwrap().tapped, "didn't untap");
    let s = advance_until(&s, |s| s.turn.number == 6 && s.turn.step == Step::Draw);
    assert!(!s.object(bears).unwrap().tapped, "untaps the turn after");
}

// ----- Jace's Defeat -----------------------------------------------------------------------

#[test]
fn jaces_defeat_counters_only_blue_spells() {
    let build = |card: OracleId| {
        Scenario::new()
            .active_player(P1)
            .hand(P0, &[JACES_DEFEAT])
            .hand(P1, &[card])
            .unknown_library(P1, 5)
            .mana(P0, ManaType::Blue, 2)
            .mana(P1, ManaType::Blue, 3)
            .mana(P1, ManaType::Red, 1)
            .build()
    };
    let s = build(LIGHTNING_BOLT);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &JACES_DEFEAT,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = build(DIVINATION);
    let s = cast(&s, P1, &DIVINATION, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &JACES_DEFEAT,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.player(P1).hand.is_empty(), "Divination was countered");
    assert_eq!(s.player(P1).library.len(), 5, "it never resolved");
    assert!(s.pending.is_none(), "not a Jace: no scry");
}

#[test]
fn jaces_defeat_scries_when_it_counters_a_jace() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[JACES_DEFEAT])
        .card_in_hand(P1, test_jace())
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast(
        &s,
        P1,
        &OracleId::new("test-jace"),
        vec![],
        Payment::from_pool(),
    );
    let jace = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &JACES_DEFEAT,
        vec![Target::Object(jace)],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

// ----- Kefnet's Last Word ------------------------------------------------------------------

#[test]
fn kefnets_last_word_steals_and_freezes_your_lands() {
    let s = Scenario::new()
        .hand(P0, &[KEFNETS_LAST_WORD, FOREST])
        .battlefield_tapped(P0, &[MOUNTAIN])
        .battlefield(P1, &[GRIZZLY_BEARS, PLAINS])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &KEFNETS_LAST_WORD,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err()
    );
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &KEFNETS_LAST_WORD,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().controller, P0);
    let s = play_land(&s, P0, &FOREST);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert!(s.object(mountain).unwrap().tapped);
    assert!(s.object(forest).unwrap().tapped, "a later land too");
    let s = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::Draw);
    assert!(!s.object(mountain).unwrap().tapped);
}

// ----- Nimble Obstructionist ---------------------------------------------------------------

/// "When you cycle this card, counter target activated or triggered ability
/// you don't control."
#[test]
fn nimble_obstructionist_cycling_counters_an_opposing_ability() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[NIMBLE_OBSTRUCTIONIST])
        .battlefield(P1, &[FAN_BEARER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let fan = s.find_on_battlefield(P1, &FAN_BEARER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, fan, "Tap target creature");
    let s = activate(
        &s,
        P1,
        fan,
        i,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let ability = s.stack.last().unwrap().ability_id.unwrap();
    let s = act(&s, GameAction::pass(P1));
    let card = s.find_in_hand(P0, &NIMBLE_OBSTRUCTIONIST).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(ability)]);
    let s = settle(&s);
    assert!(!s.object(bears).unwrap().tapped, "the tap was countered");
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "still drew");
}

#[test]
fn nimble_obstructionist_has_flash_and_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[NIMBLE_OBSTRUCTIONIST])
        .build();
    let id = s.find_on_battlefield(P0, &NIMBLE_OBSTRUCTIONIST).unwrap();
    assert!(s.has_keyword(id, Keyword::Flash) && s.has_keyword(id, Keyword::Flying));
    assert_eq!(stats(&s, id), (Some(3), Some(1)));
}

// ----- Ominous Sphinx ----------------------------------------------------------------------

#[test]
fn ominous_sphinx_shrinks_an_opposing_creature_when_you_cycle() {
    let s = Scenario::new()
        .battlefield(P0, &[OMINOUS_SPHINX, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[WINGED_SHEPHERD])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &WINGED_SHEPHERD).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature only"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert_eq!(s.power(lions), Some(0));
}

// ----- Seer of the Last Tomorrow -----------------------------------------------------------

#[test]
fn seer_of_the_last_tomorrow_mills_three_for_a_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[SEER_OF_THE_LAST_TOMORROW])
        .hand(P0, &[FOREST])
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let seer = s
        .find_on_battlefield(P0, &SEER_OF_THE_LAST_TOMORROW)
        .unwrap();
    let i = ability_index(&s, seer, "mills three");
    let s = activate(
        &s,
        P0,
        seer,
        i,
        vec![Target::Player(P1)],
        Payment {
            additional: vec![AdditionalCost::Discard(
                s.find_in_hand(P0, &FOREST).unwrap(),
            )],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P1).library.len(), 3);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

// ----- Striped Riverwinder -----------------------------------------------------------------

#[test]
fn striped_riverwinder_has_hexproof_and_cycles() {
    let s = Scenario::new()
        .battlefield(P0, &[STRIPED_RIVERWINDER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let id = s.find_on_battlefield(P0, &STRIPED_RIVERWINDER).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(id)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = Scenario::new()
        .hand(P0, &[STRIPED_RIVERWINDER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_hand(P0, &STRIPED_RIVERWINDER).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Supreme Will ------------------------------------------------------------------------

#[test]
fn supreme_will_counters_unless_they_pay_three() {
    for pays in [false, true] {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P0, &[SUPREME_WILL])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Blue, 3)
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Colorless, 3)
            .build();
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let bolt = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = cast_mode(
            &s,
            P0,
            &SUPREME_WILL,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
            Some(0),
        );
        let s = resolve_top(&s);
        let s = pay(&s, P1, pays.then(Payment::from_pool));
        let s = settle(&s);
        assert_eq!(s.player(P0).life, if pays { 17 } else { 20 });
    }
}

#[test]
fn supreme_will_digs_for_a_card() {
    let s = Scenario::new()
        .hand(P0, &[SUPREME_WILL])
        .library(P0, &[FOREST, MOUNTAIN, PLAINS, SWAMP, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast_mode(&s, P0, &SUPREME_WILL, vec![], Payment::from_pool(), Some(1));
    let s = resolve_top(&s);
    let pick = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![pick]);
    let s = if s.pending.is_some() {
        // The rest go to the bottom in an order of the player's choice.
        let rest = s.player(P0).library[..3].to_vec();
        choose(&s, P0, rest)
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Island",
        "the fifth card is now on top"
    );
}

// ----- Swarm Intelligence ------------------------------------------------------------------

#[test]
fn swarm_intelligence_may_copy_an_instant_or_sorcery() {
    for (answer, life) in [(1, 14), (0, 17)] {
        let s = Scenario::new()
            .battlefield(P0, &[SWARM_INTELLIGENCE])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let mut s = option(&s, P0, answer);
        // "You may choose new targets": keep the same ones.
        if s.pending.is_some() {
            s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        }
        let s = settle(&s);
        assert_eq!(s.player(P1).life, life);
    }
}

// ----- Tragic Lesson -----------------------------------------------------------------------

/// Tragic Lesson: draw two, then discard a card unless you return a land
/// you control to its owner's hand.
#[test]
fn tragic_lesson_discards_unless_you_return_a_land() {
    let build = |land: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[TRAGIC_LESSON])
            .library(P0, &[FOREST, MOUNTAIN])
            .mana(P0, ManaType::Blue, 3);
        if land {
            sc = sc.battlefield(P0, &[PLAINS]);
        }
        sc.build()
    };
    // No land: the discard is forced.
    let s = settle(&cast(
        &build(false),
        P0,
        &TRAGIC_LESSON,
        vec![],
        Payment::from_pool(),
    ));
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    assert_eq!(s.player(P0).hand.len(), 1);
    // A land: return it instead (option 0), or discard (option 1).
    let s = settle(&cast(
        &build(true),
        P0,
        &TRAGIC_LESSON,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert_eq!(s.player(P0).hand.len(), 3);
    let s = settle(&cast(
        &build(true),
        P0,
        &TRAGIC_LESSON,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Unesh, Criosphinx Sovereign ---------------------------------------------------------

/// Unesh: Sphinx spells you cast cost {2} less (not Unesh itself).
#[test]
fn unesh_makes_sphinx_spells_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[UNESH_CRIOSPHINX_SOVEREIGN])
        .hand(P0, &[OMINOUS_SPHINX, GRIZZLY_BEARS])
        .unknown_library(P0, 8)
        .mana(P0, ManaType::Blue, 3)
        .build();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(&s, P0, &OMINOUS_SPHINX, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &OMINOUS_SPHINX).is_some());
}

/// "Whenever Unesh or another Sphinx you control enters, reveal the top four
/// cards of your library. An opponent separates those cards into two piles.
/// Put one pile into your hand and the other into your graveyard."
#[test]
fn unesh_reveals_four_and_an_opponent_separates_them() {
    let s = Scenario::new()
        .hand(P0, &[UNESH_CRIOSPHINX_SOVEREIGN])
        .library(P0, &[FOREST, MOUNTAIN, PLAINS, SWAMP, ISLAND])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNESH_CRIOSPHINX_SOVEREIGN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // P1 separates the four cards: two and two.
    let Some(Decision::EffectChoice { .. }) = s.pending.clone() else {
        panic!("expected a separation, got {:?}", s.pending);
    };
    let first_two: Vec<ObjectId> = s.player(P0).library[..2].to_vec();
    let s = choose(&s, P1, first_two);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChoosePile { piles, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a pile choice, got {:?}", s.pending)
    };
    assert_eq!(piles[0].len() + piles[1].len(), 4);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

// ----- Unquenchable Thirst -----------------------------------------------------------------

#[test]
fn unquenchable_thirst_taps_with_a_desert_and_keeps_it_tapped() {
    let run = |desert_in_play: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[UNQUENCHABLE_THIRST])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Blue, 2)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10);
        if desert_in_play {
            sc = sc.permanent(P0, desert());
        }
        let s = sc.build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = settle(&cast(
            &s,
            P0,
            &UNQUENCHABLE_THIRST,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        (s, bears)
    };
    let (s, bears) = run(true);
    assert!(s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.object(bears).unwrap().tapped, "doesn't untap");
    let (s, bears) = run(false);
    assert!(!s.object(bears).unwrap().tapped);
}

/// Proven Combatant: eternalize {4}{U}{U}: a 4/4 black Zombie token.
#[test]
fn proven_combatant_eternalizes() {
    let s = Scenario::new()
        .graveyard(P0, &[PROVEN_COMBATANT])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &PROVEN_COMBATANT,
        "Eternalize",
        Payment::from_pool(),
    );
    let token = s.find_on_battlefield_named(P0, "Proven Combatant").unwrap();
    let c = s.characteristics(token).unwrap();
    assert!(c.is_token && c.has_subtype("Zombie"));
    assert_eq!(c.colors, vec![Color::Black]);
    assert_eq!(c.mana_cost, None);
    assert_eq!((s.power(token), s.toughness(token)), (Some(4), Some(4)));
    exiled(&s, &PROVEN_COMBATANT);
}

/// Champion of Wits: entering, you may draw cards equal to its power, then
/// discard two; the eternalized 4/4 draws four.
#[test]
fn champion_of_wits_draws_its_power_then_discards_two() {
    let s = Scenario::new()
        .graveyard(P0, &[CHAMPION_OF_WITS])
        .unknown_library(P0, 8)
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &CHAMPION_OF_WITS,
        "Eternalize",
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 4);
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, hand[..2].to_vec());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// Sinuous Striker: {U}: +1/-1; eternalize with a discard.
#[test]
fn sinuous_striker_pumps_and_eternalizes_with_a_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[SINUOUS_STRIKER])
        .graveyard(P0, &[SINUOUS_STRIKER])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let id = s.find_on_battlefield(P0, &SINUOUS_STRIKER).unwrap();
    let i = ability_index(&s, id, "{U}:");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(1)));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::from_pool()
    };
    let s = activate_from_graveyard(&s, P0, &SINUOUS_STRIKER, "Eternalize", pay);
    let tokens: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 1);
    assert_eq!(s.power(tokens[0]), Some(4));
}

/// Vizier of the Anointed: entering, it may put a creature card with
/// eternalize or embalm from the library into the graveyard; activating an
/// eternalize ability draws a card.
#[test]
fn vizier_of_the_anointed_stocks_the_graveyard_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[VIZIER_OF_THE_ANOINTED])
        .library(
            P0,
            &[GRIZZLY_BEARS, PROVEN_COMBATANT, HILL_GIANT, SIEGE_WURM],
        )
        .mana(P0, ManaType::Blue, 10)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &VIZIER_OF_THE_ANOINTED,
        vec![],
        Payment::from_pool(),
    )));
    let s = option(&s, P0, 1);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let combatant = find_in_library(&s, P0, &PROVEN_COMBATANT).unwrap();
    let s = choose(&s, P0, vec![combatant]);
    assert!(s.find_in_graveyard(P0, &PROVEN_COMBATANT).is_some());
    let hand = s.player(P0).hand.len();
    let card = s.find_in_graveyard(P0, &PROVEN_COMBATANT).unwrap();
    let i = ability_index(&s, card, "Eternalize");
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the draw triggers on activation");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Spellweaver Eternal: prowess and afflict 2.
#[test]
fn spellweaver_eternal_afflicts_two() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[SPELLWEAVER_ETERNAL])
            .battlefield(P1, &[BEAR_CUB])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &SPELLWEAVER_ETERNAL).unwrap();
    let blocker = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[id], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = resolve_top(&block(&s, P1, blocker, id));
    assert_eq!(s.player(P1).life, 18);
    assert!(
        s.object(id)
            .unwrap()
            .card
            .abilities
            .contains(&Ability::prowess())
    );
}

/// Eternal of Harsh Truths: afflict 2; attacking unblocked, draw a card.
#[test]
fn eternal_of_harsh_truths_afflicts_or_draws() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[ETERNAL_OF_HARSH_TRUTHS])
            .battlefield(P1, &[BEAR_CUB])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &ETERNAL_OF_HARSH_TRUTHS).unwrap();
    let blocker = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let attacked = attack(&s, P0, &[id], P1);
    let at_blocks = advance_until(&attacked, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = resolve_top(&block(&at_blocks, P1, blocker, id));
    assert_eq!(s.player(P1).life, 18);
    let hand = at_blocks.player(P0).hand.len();
    let s = act(&at_blocks, GameAction::declare_blockers(P1, vec![]).build());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(s.player(P1).life, 20);
}

/// Fraying Sanity: a token isn't a card (rule 108.2b).
#[test]
fn fraying_sanity_ignores_tokens() {
    let token = CardDefinition::creature_token("Test Spirit", &[], &["Spirit"], 1, 1);
    let mut s = Scenario::new()
        .battlefield(P0, &[FRAYING_SANITY])
        .permanent(P1, token)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P1, 5)
        .build();
    let sanity = s.find_on_battlefield(P0, &FRAYING_SANITY).unwrap();
    s.object_mut(sanity).unwrap().attached_to_player = Some(P1);
    let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(token)],
        Payment::from_pool(),
    ));
    assert!(s.object(token).is_none(), "it died");
    let s = settle(&advance_until(&s, |s| s.turn.step == Step::End));
    assert_eq!(s.player(P1).library.len(), 5);
}
