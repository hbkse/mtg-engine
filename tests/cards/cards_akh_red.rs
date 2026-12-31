//! Behaviour tests for the red Amonkhet (AKH) cards, each checked against
//! its oracle text and rulings.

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

fn minus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::MinusOneMinusOne)
}

fn cycle(s: &GameState, player: PlayerId, card: ObjectId) -> GameState {
    let i = ability_index(s, card, "Cycling");
    settle(&activate(s, player, card, i, vec![], Payment::from_pool()).unwrap())
}

fn token_named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.permanents()
        .find(|o| o.controller == player && o.card.name == name && o.card.is_token)
        .map(|o| o.id)
        .unwrap_or_else(|| panic!("no {name} token"))
}

fn declare_ok(s: &GameState, player: PlayerId, attackers: &[ObjectId]) -> bool {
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
    .is_ok()
}

// ----- Bloodlust Inciter -------------------------------------------------------------------

#[test]
fn bloodlust_inciter_gives_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODLUST_INCITER, GRIZZLY_BEARS])
        .build();
    let inciter = s.find_on_battlefield(P0, &BLOODLUST_INCITER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, inciter, "gains haste");
    let s = settle(
        &activate(
            &s,
            P0,
            inciter,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(s.object(inciter).unwrap().tapped);
}

// ----- Bloodrage Brawler -------------------------------------------------------------------

#[test]
fn bloodrage_brawler_discards_a_card_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[BLOODRAGE_BRAWLER, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLOODRAGE_BRAWLER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        let c = s.player(P0).hand[0];
        choose(&s, P0, vec![c])
    } else {
        s
    };
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    // With no other card: nothing happens.
    let s = Scenario::new()
        .hand(P0, &[BLOODRAGE_BRAWLER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &BLOODRAGE_BRAWLER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    let id = s.find_on_battlefield(P0, &BLOODRAGE_BRAWLER).unwrap();
    assert_eq!(stats(&s, id), (Some(4), Some(3)));
}

// ----- Brute Strength ----------------------------------------------------------------------

#[test]
fn brute_strength_pumps_and_gives_trample() {
    let s = Scenario::new()
        .hand(P0, &[BRUTE_STRENGTH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &BRUTE_STRENGTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, bears), (Some(5), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

// ----- By Force ----------------------------------------------------------------------------

#[test]
fn by_force_destroys_x_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[BY_FORCE])
        .battlefield(P1, &[SOL_RING, SOL_RING, SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let rings = s.find_all_on_battlefield(P1, &SOL_RING);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // X is 2: exactly two artifacts.
    assert!(
        apply(
            &s,
            GameAction::cast(P0, s.find_in_hand(P0, &BY_FORCE).unwrap())
                .targets(vec![Target::Object(rings[0])])
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(
        apply(
            &s,
            GameAction::cast(P0, s.find_in_hand(P0, &BY_FORCE).unwrap())
                .targets(vec![Target::Object(rings[0]), Target::Object(bears)])
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "artifacts only"
    );
    let s = settle(&cast_x(
        &s,
        P0,
        &BY_FORCE,
        vec![Target::Object(rings[0]), Target::Object(rings[1])],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(s.find_all_on_battlefield(P1, &SOL_RING).len(), 1);
}

// ----- Cartouche of Zeal -------------------------------------------------------------------

/// Cartouche of Zeal: "When this Aura enters, target creature can't block
/// this turn. Enchanted creature gets +1/+1 and has haste."
#[test]
fn cartouche_of_zeal_stops_a_blocker_and_buffs() {
    let s = Scenario::new()
        .hand(P0, &[CARTOUCHE_OF_ZEAL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CARTOUCHE_OF_ZEAL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert_eq!(stats(&s, bears), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Haste));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: lions,
                    attacker: bears
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Consuming Fervor --------------------------------------------------------------------

#[test]
fn consuming_fervor_pumps_and_then_eats_the_creature() {
    let s = Scenario::new()
        .hand(P0, &[CONSUMING_FERVOR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CONSUMING_FERVOR,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, bears), (Some(5), Some(5)));
    // The enchanted creature's controller's upkeep, not the opponent's.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let s = settle(&s);
    assert_eq!(minus(&s, bears), 0);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    let s = settle(&resolve_top(&s));
    assert_eq!(minus(&s, bears), 1);
    assert_eq!(stats(&s, bears), (Some(4), Some(4)));
}

// ----- Deem Worthy -------------------------------------------------------------------------

#[test]
fn deem_worthy_deals_seven_and_its_cycling_may_deal_two() {
    let s = Scenario::new()
        .hand(P0, &[DEEM_WORTHY])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DEEM_WORTHY,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    for (answer, dead) in [(1, true), (0, false)] {
        let s = Scenario::new()
            .hand(P0, &[DEEM_WORTHY])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Red, 4)
            .build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let card = s.find_in_hand(P0, &DEEM_WORTHY).unwrap();
        let i = ability_index(&s, card, "Cycling");
        let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
        let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, answer);
        let s = settle(&s);
        assert_eq!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(), dead);
        assert!(s.find_in_hand(P0, &FOREST).is_some());
    }
}

// ----- Desert Cerodon ----------------------------------------------------------------------

#[test]
fn desert_cerodon_is_a_six_four_that_cycles() {
    let s = Scenario::new().battlefield(P0, &[DESERT_CERODON]).build();
    let id = s.find_on_battlefield(P0, &DESERT_CERODON).unwrap();
    assert_eq!(stats(&s, id), (Some(6), Some(4)));
    let s = Scenario::new()
        .hand(P0, &[DESERT_CERODON])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand(P0, &DESERT_CERODON).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Flameblade Adept --------------------------------------------------------------------

#[test]
fn flameblade_adept_has_menace_and_grows_when_you_cycle() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAMEBLADE_ADEPT])
        .hand(P0, &[WINGED_SHEPHERD])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let adept = s.find_on_battlefield(P0, &FLAMEBLADE_ADEPT).unwrap();
    assert!(s.has_keyword(adept, Keyword::Menace));
    let card = s.find_in_hand(P0, &WINGED_SHEPHERD).unwrap();
    let s = cycle(&s, P0, card);
    assert_eq!(stats(&s, adept), (Some(2), Some(2)));
}

// ----- Glorious End ------------------------------------------------------------------------

/// Glorious End: end the turn; at the beginning of your next end step, you
/// lose the game.
#[test]
fn glorious_end_ends_the_turn_and_costs_you_the_game_later() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[GLORIOUS_END])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    // In response: the Bolt is exiled from the stack and never resolves.
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &GLORIOUS_END, vec![], Payment::from_pool());
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20, "the Bolt was exiled from the stack");
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none());
    assert_eq!(s.status, GameStatus::InProgress);
    // Turn 2 is yours: its end step is the next one.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    let s = settle(&s);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P1) });
}

// ----- Harsh Mentor ------------------------------------------------------------------------

/// Harsh Mentor: whenever an opponent activates an ability of an artifact,
/// creature, or land that isn't a mana ability, it deals 2 damage to them.
#[test]
fn harsh_mentor_punishes_opposing_activated_abilities() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HARSH_MENTOR, BEAR_CUB])
        .battlefield(P1, &[FAN_BEARER, FOREST])
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let fan = s.find_on_battlefield(P1, &FAN_BEARER).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // A mana ability doesn't count.
    let tapped = activate(&s, P1, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(settle(&tapped).player(P1).life, 20);
    let i = ability_index(&s, fan, "Tap target creature");
    let s = activate(
        &s,
        P1,
        fan,
        i,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18);
}

// ----- Hazoret the Fervent -----------------------------------------------------------------

#[test]
fn hazoret_attacks_only_with_one_or_fewer_cards_in_hand() {
    let build = |hand: &[OracleId]| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HAZORET_THE_FERVENT])
            .hand(P0, hand)
            .build()
    };
    let s = build(&[FOREST, MOUNTAIN]);
    let hazoret = s.find_on_battlefield(P0, &HAZORET_THE_FERVENT).unwrap();
    assert!(s.has_keyword(hazoret, Keyword::Indestructible));
    assert!(s.has_keyword(hazoret, Keyword::Haste));
    assert!(!declare_ok(&s, P0, &[hazoret]));
    let s = build(&[FOREST]);
    assert!(declare_ok(&s, P0, &[hazoret]));
    let s = build(&[]);
    assert!(declare_ok(&s, P0, &[hazoret]));
}

#[test]
fn hazoret_discards_to_burn_the_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[HAZORET_THE_FERVENT])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let hazoret = s.find_on_battlefield(P0, &HAZORET_THE_FERVENT).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, hazoret, "Discard a card");
    let s = settle(
        &activate(
            &s,
            P0,
            hazoret,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

// ----- Hazoret's Favor ---------------------------------------------------------------------

#[test]
fn hazorets_favor_pumps_at_combat_and_sacrifices_at_the_end_step() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[HAZORETS_FAVOR, GRIZZLY_BEARS])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let to_trigger = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        })
    };
    let s = to_trigger(&build());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = option(&s, P0, 1);
    assert_eq!(s.power(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    // Declining: nothing changes.
    let s = to_trigger(&build());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = option(&s, P0, 0);
    assert_eq!(s.power(bears), Some(2));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Heart-Piercer Manticore -------------------------------------------------------------

/// Heart-Piercer Manticore: sacrifice another creature; when you do, it
/// deals damage equal to that creature's power to any target.
#[test]
fn heart_piercer_manticore_sacrifices_for_damage() {
    let s = Scenario::new()
        .hand(P0, &[HEART_PIERCER_MANTICORE])
        .battlefield(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 4)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEART_PIERCER_MANTICORE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![angel]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P1).life, 16, "the Angel's power, 4");
}

#[test]
fn heart_piercer_manticore_may_decline_and_embalms() {
    let s = Scenario::new()
        .hand(P0, &[HEART_PIERCER_MANTICORE])
        .battlefield(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEART_PIERCER_MANTICORE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P1).life, 20);

    let s = Scenario::new()
        .graveyard(P0, &[HEART_PIERCER_MANTICORE])
        .mana(P0, ManaType::Red, 6)
        .build();
    let id = s.find_in_graveyard(P0, &HEART_PIERCER_MANTICORE).unwrap();
    let i = ability_index(&s, id, "Embalm");
    let s = settle(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let token = token_named(&s, P0, "Heart-Piercer Manticore");
    let c = s.characteristics(token).unwrap();
    assert!(c.has_subtype("Zombie") && c.has_subtype("Manticore"));
}

// ----- Hyena Pack --------------------------------------------------------------------------

#[test]
fn hyena_pack_is_a_three_four() {
    let s = Scenario::new().battlefield(P0, &[HYENA_PACK]).build();
    let id = s.find_on_battlefield(P0, &HYENA_PACK).unwrap();
    assert_eq!(stats(&s, id), (Some(3), Some(4)));
}

// ----- Limits of Solidarity ----------------------------------------------------------------

#[test]
fn limits_of_solidarity_steals_untaps_and_gives_haste_until_end_of_turn() {
    let s = Scenario::new()
        .hand(P0, &[LIMITS_OF_SOLIDARITY])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIMITS_OF_SOLIDARITY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().controller, P0);
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.object(bears).unwrap().controller, P1);
}

#[test]
fn limits_of_solidarity_cycles() {
    let s = Scenario::new()
        .hand(P0, &[LIMITS_OF_SOLIDARITY])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &LIMITS_OF_SOLIDARITY).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Magma Spray -------------------------------------------------------------------------

#[test]
fn magma_spray_exiles_a_creature_it_kills() {
    let s = Scenario::new()
        .hand(P0, &[MAGMA_SPRAY])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MAGMA_SPRAY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none(), "exiled");
    // A creature that survives is untouched in the graveyard sense.
    let s = Scenario::new()
        .hand(P0, &[MAGMA_SPRAY])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MAGMA_SPRAY,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

// ----- Manticore of the Gauntlet -----------------------------------------------------------

#[test]
fn manticore_of_the_gauntlet_marks_your_creature_and_burns_an_opponent() {
    let s = Scenario::new()
        .hand(P0, &[MANTICORE_OF_THE_GAUNTLET])
        .battlefield(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 5)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MANTICORE_OF_THE_GAUNTLET,
        vec![],
        Payment::from_pool(),
    ));
    // Not yourself.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel), Target::Player(P0)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent"
    );
    let s = settle(&choose_targets(
        &s,
        P0,
        vec![Target::Object(angel), Target::Player(P1)],
    ));
    assert_eq!(minus(&s, angel), 1);
    assert_eq!(s.player(P1).life, 17);
}

// ----- Minotaur Sureshot -------------------------------------------------------------------

#[test]
fn minotaur_sureshot_has_reach_and_firebreathing() {
    let s = Scenario::new()
        .battlefield(P0, &[MINOTAUR_SURESHOT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let id = s.find_on_battlefield(P0, &MINOTAUR_SURESHOT).unwrap();
    assert!(s.has_keyword(id, Keyword::Reach));
    let i = ability_index(&s, id, "gets +1/+0");
    let s = settle(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, id), (Some(3), Some(3)));
}

// ----- Nimble-Blade Khenra -----------------------------------------------------------------

#[test]
fn nimble_blade_khenra_has_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[NIMBLE_BLADE_KHENRA])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let khenra = s.find_on_battlefield(P0, &NIMBLE_BLADE_KHENRA).unwrap();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(stats(&s, khenra), (Some(1), Some(3)), "a creature spell");
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, khenra), (Some(2), Some(4)), "prowess");
}

// ----- Pathmaker Initiate ------------------------------------------------------------------

#[test]
fn pathmaker_initiate_makes_a_small_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[PATHMAKER_INITIATE, SAVANNAH_LIONS, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let initiate = s.find_on_battlefield(P0, &PATHMAKER_INITIATE).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, initiate, "can't be blocked");
    assert!(
        activate(
            &s,
            P0,
            initiate,
            i,
            vec![Target::Object(angel)],
            Payment::default()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            initiate,
            i,
            vec![Target::Object(lions)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[lions], P1);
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
                    attacker: lions
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Pursue Glory ------------------------------------------------------------------------

#[test]
fn pursue_glory_pumps_attackers_only_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[PURSUE_GLORY])
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = settle(&cast(
        &s,
        P0,
        &PURSUE_GLORY,
        vec![],
        Payment::tap(&s.find_all_on_battlefield(P0, &MOUNTAIN)),
    ));
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.power(lions), Some(2));
    let s = Scenario::new()
        .hand(P0, &[PURSUE_GLORY])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &PURSUE_GLORY).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Sweltering Suns ---------------------------------------------------------------------

#[test]
fn sweltering_suns_hits_every_creature_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[SWELTERING_SUNS])
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SWELTERING_SUNS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(s.object(angel).unwrap().damage, 3);
    let s = Scenario::new()
        .hand(P0, &[SWELTERING_SUNS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let card = s.find_in_hand(P0, &SWELTERING_SUNS).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Thresher Lizard ---------------------------------------------------------------------

#[test]
fn thresher_lizard_grows_with_few_cards_in_hand() {
    let build = |hand: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[THRESHER_LIZARD])
            .hand(P0, hand)
            .build()
    };
    let s = build(&[FOREST, MOUNTAIN]);
    let id = s.find_on_battlefield(P0, &THRESHER_LIZARD).unwrap();
    assert_eq!(stats(&s, id), (Some(3), Some(2)));
    for hand in [&[FOREST][..], &[][..]] {
        let s = build(hand);
        let id = s.find_on_battlefield(P0, &THRESHER_LIZARD).unwrap();
        assert_eq!(stats(&s, id), (Some(4), Some(4)));
    }
}

// ----- Trial of Zeal -----------------------------------------------------------------------

#[test]
fn trial_of_zeal_deals_three_to_any_target() {
    let s = Scenario::new()
        .hand(P0, &[TRIAL_OF_ZEAL])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &TRIAL_OF_ZEAL, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    let s = Scenario::new()
        .hand(P0, &[TRIAL_OF_ZEAL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &TRIAL_OF_ZEAL, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn trial_of_zeal_returns_when_your_cartouche_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[TRIAL_OF_ZEAL, BEAR_CUB])
        .hand(P0, &[CARTOUCHE_OF_SOLIDARITY])
        .mana(P0, ManaType::White, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CARTOUCHE_OF_SOLIDARITY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &TRIAL_OF_ZEAL).is_some());
}

// ----- Violent Impact ----------------------------------------------------------------------

#[test]
fn violent_impact_destroys_an_artifact_or_land_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[VIOLENT_IMPACT])
        .battlefield(P1, &[SOL_RING, FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &VIOLENT_IMPACT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &VIOLENT_IMPACT,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    let s = Scenario::new()
        .hand(P0, &[VIOLENT_IMPACT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &VIOLENT_IMPACT).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Warfire Javelineer ------------------------------------------------------------------

#[test]
fn warfire_javelineer_deals_damage_for_each_instant_and_sorcery_in_your_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[WARFIRE_JAVELINEER])
        .graveyard(P0, &[LIGHTNING_BOLT, MURDER, GRIZZLY_BEARS])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WARFIRE_JAVELINEER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

/// Insult: damage from sources you control this turn is doubled; Injury
/// (aftermath, a source you control) then deals 4 to a creature and 4 to a
/// player.
#[test]
fn insult_injury_doubles_its_own_aftermath() {
    let s = Scenario::new()
        .hand(P0, &[INSULT_INJURY])
        .battlefield(P1, &[SIEGE_WURM])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast_first_half(&s, P0, &INSULT_INJURY, vec![]));
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let s = resolve_top(&cast_aftermath(
        &s,
        P0,
        &INSULT_INJURY,
        vec![Target::Object(wurm), Target::Player(P1)],
        0,
    ));
    assert_eq!(s.object(wurm).unwrap().damage, 4);
    assert_eq!(s.player(P1).life, 16);
    exiled(&s, &INSULT_INJURY);
}

/// Emberhorn Minotaur: exerted, +1/+1 and menace.
#[test]
fn emberhorn_minotaur_exerts_for_menace() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[EMBERHORN_MINOTAUR])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &EMBERHORN_MINOTAUR).unwrap();
    let s = resolve_top(&attack_exerting(&s, P0, &[id], &[id], P1));
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(4)));
    assert!(s.has_keyword(id, Keyword::Menace));
    assert!(s.object(id).unwrap().tapped);
}

/// Nef-Crop Entangler (trample): exerted, +1/+2.
#[test]
fn nef_crop_entangler_exerts_for_plus_one_two() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[NEF_CROP_ENTANGLER])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &NEF_CROP_ENTANGLER).unwrap();
    assert!(s.has_keyword(id, Keyword::Trample));
    let s = resolve_top(&attack_exerting(&s, P0, &[id], &[id], P1));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
    assert!(s.object(id).unwrap().tapped);
}

/// Ahn-Crop Crasher (haste): exerted, target creature can't block this
/// turn.
#[test]
fn ahn_crop_crasher_exerts_to_stop_a_blocker() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[AHN_CROP_CRASHER])
            .battlefield(P1, &[HILL_GIANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &AHN_CROP_CRASHER).unwrap();
    assert!(s.has_keyword(id, Keyword::Haste));
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack_exerting(&s, P0, &[id], &[id], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: giant,
                    attacker: id,
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Battlefield Scavenger: whenever you exert a creature, you may discard a
/// card; if you do, draw a card.
#[test]
fn battlefield_scavenger_rummages_when_you_exert() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[BATTLEFIELD_SCAVENGER])
            .hand(P0, &[FOREST])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &BATTLEFIELD_SCAVENGER).unwrap();
    let s = resolve_top(&attack_exerting(&s, P0, &[id], &[id], P1));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Combat Celebrant: exerted, it untaps your other creatures and adds a
/// combat phase; in that combat it can't be exerted again ("if it hasn't
/// been exerted this turn").
#[test]
fn combat_celebrant_exerts_for_an_extra_combat_once() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[COMBAT_CELEBRANT, GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &COMBAT_CELEBRANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&attack_exerting(&s, P0, &[id, bears], &[id], P1));
    assert!(!s.object(bears).unwrap().tapped);
    let s = at_declare_attackers(&s);
    assert_eq!(s.player(P1).life, 14);
    assert!(try_attack_exerting(&s, P0, &[bears], &[id], P1).is_err());
    let option = queries::attack_options(&s, P0);
    assert!(option.iter().all(|o| !o.can_exert));
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 12);
}

/// Glorybringer (flying, haste): exerted, it deals 4 damage to target
/// non-Dragon creature an opponent controls.
#[test]
fn glorybringer_exerts_to_burn_a_non_dragon() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[GLORYBRINGER])
            .battlefield(P1, &[SIEGE_WURM, SHIVAN_DRAGON])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &GLORYBRINGER).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying) && s.has_keyword(id, Keyword::Haste));
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let dragon = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let s = attack_exerting(&s, P0, &[id], &[id], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(dragon)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(wurm)]));
    assert_eq!(s.object(wurm).unwrap().damage, 4);
}

/// Trueheart Twins: whenever you exert a creature, creatures you control
/// get +1/+0.
#[test]
fn trueheart_twins_pumps_when_you_exert() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[TRUEHEART_TWINS, GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &TRUEHEART_TWINS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&attack_exerting(&s, P0, &[id], &[id], P1));
    assert_eq!(s.power(id), Some(5));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(2)));
}

/// Soul-Scar Mage: a Shock at an opponent's creature puts two -1/-1
/// counters on it instead of dealing damage (and prowess triggers).
#[test]
fn soul_scar_mage_turns_burn_into_minus_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_SCAR_MAGE])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mage = s.find_on_battlefield(P0, &SOUL_SCAR_MAGE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(mage), Some(2), "prowess");
    let o = s.object(giant).unwrap();
    assert_eq!(o.damage, 0);
    assert_eq!(o.counter(&CounterKind::MinusOneMinusOne), 2);
}

/// Rule 701.43a: an exerted permanent doesn't untap during the exerting
/// player's next untap step: exerted by a player who borrowed it, it untaps
/// as usual for its owner.
#[test]
fn glorybringer_exerted_by_another_player_untaps_for_its_owner() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[GLORYBRINGER])
        .hand(P0, &[ACT_OF_TREASON])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let dragon = bf(&s, P1, &GLORYBRINGER);
    let s = play(&s, P0, &ACT_OF_TREASON, vec![Target::Object(dragon)]);
    let s = attack_exerting(&to_declare_attackers(&s), P0, &[dragon], &[dragon], P1);
    assert!(s.object(dragon).unwrap().tapped);
    let s = to_next_turn(&s);
    let dragon = s.object(dragon).unwrap();
    assert_eq!((dragon.controller, dragon.tapped), (P1, false));
}
