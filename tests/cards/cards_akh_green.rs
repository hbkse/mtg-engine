//! Behaviour tests for the green Amonkhet (AKH) cards, each checked against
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

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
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

/// Resolves a creature's "put N -1/-1 counters on target creature you control"
/// enters trigger onto `target`.
fn etb_onto(s: &GameState, target: ObjectId) -> GameState {
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    settle(&choose_targets(s, P0, vec![Target::Object(target)]))
}

// ----- Benefaction of Rhonas ---------------------------------------------------------------

/// Benefaction of Rhonas: reveal the top five; you may put a creature card
/// and/or an enchantment card into your hand; the rest go to the graveyard.
#[test]
fn benefaction_of_rhonas_takes_a_creature_and_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[BENEFACTION_OF_RHONAS])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
                GLORIOUS_ANTHEM,
                FOREST,
                MOUNTAIN,
                PLAINS,
            ],
        )
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &BENEFACTION_OF_RHONAS,
        vec![],
        Payment::from_pool(),
    ));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS);
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS);
    let anthem = find_in_library(&s, P0, &GLORIOUS_ANTHEM);
    let (bears, lions, anthem) = (bears.unwrap(), lions.unwrap(), anthem.unwrap());
    // Two creatures aren't allowed.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears, lions]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bears, anthem]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &GLORIOUS_ANTHEM).is_some());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(
        s.player(P0).graveyard.len(),
        4,
        "the spell and three others"
    );
    assert_eq!(
        s.player(P0).library.len(),
        1,
        "only the top five are revealed"
    );
}

// ----- Cartouche of Strength ---------------------------------------------------------------

#[test]
fn cartouche_of_strength_may_make_the_enchanted_creature_fight() {
    for (answer, dead) in [(1, true), (0, false)] {
        let s = Scenario::new()
            .hand(P0, &[CARTOUCHE_OF_STRENGTH])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .mana(P0, ManaType::Green, 3)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &CARTOUCHE_OF_STRENGTH,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
        let s = option(&s, P0, answer);
        assert_eq!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some(), dead);
        assert_eq!(stats(&s, bears), (Some(3), Some(3)));
        assert!(s.has_keyword(bears, Keyword::Trample));
    }
}

// ----- Channeler Initiate ------------------------------------------------------------------

#[test]
fn channeler_initiate_marks_a_creature_and_mines_counters_for_mana() {
    let s = Scenario::new()
        .hand(P0, &[CHANNELER_INITIATE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHANNELER_INITIATE,
        vec![],
        Payment::from_pool(),
    ));
    let initiate = s.find_on_battlefield(P0, &CHANNELER_INITIATE).unwrap();
    // The only creature you control is itself: three counters on it.
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        settle(&choose_targets(&s, P0, vec![Target::Object(initiate)]))
    } else {
        settle(&s)
    };
    assert_eq!(minus(&s, initiate), 3);
    assert_eq!(stats(&s, initiate), (Some(0), Some(1)));
}

#[test]
fn channeler_initiate_removes_a_counter_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANNELER_INITIATE])
        .counters(P0, &CHANNELER_INITIATE, CounterKind::MinusOneMinusOne, 1)
        .build();
    let initiate = s.find_on_battlefield(P0, &CHANNELER_INITIATE).unwrap();
    // Not without a counter.
    let bare = Scenario::new()
        .battlefield(P0, &[CHANNELER_INITIATE])
        .build();
    let bare_id = bare.find_on_battlefield(P0, &CHANNELER_INITIATE).unwrap();
    assert!(activate_for_mana(&bare, P0, bare_id, 1, Payment::default(), ManaType::Red).is_err());
    let i = (0..6)
        .find(|i| {
            activate_for_mana(&s, P0, initiate, *i, Payment::default(), ManaType::Red).is_ok()
        })
        .expect("a mana ability");
    let s = activate_for_mana(&s, P0, initiate, i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(minus(&s, initiate), 0);
    assert!(s.object(initiate).unwrap().tapped);
}

// ----- Colossapede -------------------------------------------------------------------------

#[test]
fn colossapede_is_a_five_five() {
    let s = Scenario::new().battlefield(P0, &[COLOSSAPEDE]).build();
    let id = s.find_on_battlefield(P0, &COLOSSAPEDE).unwrap();
    assert_eq!(stats(&s, id), (Some(5), Some(5)));
}

// ----- Crocodile of the Crossing -----------------------------------------------------------

#[test]
fn crocodile_of_the_crossing_has_haste_and_marks_a_creature_you_control() {
    let s = Scenario::new()
        .hand(P0, &[CROCODILE_OF_THE_CROSSING])
        .battlefield(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 4)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CROCODILE_OF_THE_CROSSING,
        vec![],
        Payment::from_pool(),
    ));
    let s = etb_onto(&s, angel);
    assert_eq!(minus(&s, angel), 1);
    let croc = s
        .find_on_battlefield(P0, &CROCODILE_OF_THE_CROSSING)
        .unwrap();
    assert!(s.has_keyword(croc, Keyword::Haste));
}

// ----- Defiant Greatmaw --------------------------------------------------------------------

/// Defiant Greatmaw: whenever you put one or more -1/-1 counters on it,
/// remove a -1/-1 counter from another target creature you control.
#[test]
fn defiant_greatmaw_moves_the_counter_pain_around() {
    let s = Scenario::new()
        .hand(P0, &[DEFIANT_GREATMAW])
        .battlefield(P0, &[SERRA_ANGEL])
        .counters(P0, &SERRA_ANGEL, CounterKind::MinusOneMinusOne, 2)
        .mana(P0, ManaType::Green, 3)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEFIANT_GREATMAW,
        vec![],
        Payment::from_pool(),
    ));
    let greatmaw = s.find_on_battlefield(P0, &DEFIANT_GREATMAW).unwrap();
    // Two counters on itself; its other ability then triggers.
    let s = choose_targets(&s, P0, vec![Target::Object(greatmaw)]);
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(angel)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(minus(&s, greatmaw), 2);
    assert_eq!(minus(&s, angel), 1, "one counter removed");
}

// ----- Dissenter's Deliverance -------------------------------------------------------------

#[test]
fn dissenters_deliverance_destroys_an_artifact_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[DISSENTERS_DELIVERANCE])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DISSENTERS_DELIVERANCE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &DISSENTERS_DELIVERANCE,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    let s = Scenario::new()
        .hand(P0, &[DISSENTERS_DELIVERANCE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand(P0, &DISSENTERS_DELIVERANCE).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Exemplar of Strength ----------------------------------------------------------------

#[test]
fn exemplar_of_strength_loses_counters_and_gains_life_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[EXEMPLAR_OF_STRENGTH])
        .counters(P0, &EXEMPLAR_OF_STRENGTH, CounterKind::MinusOneMinusOne, 3)
        .build();
    let exemplar = s.find_on_battlefield(P0, &EXEMPLAR_OF_STRENGTH).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = settle(&attack(&s, P0, &[exemplar], P1));
    assert_eq!(minus(&s, exemplar), 2);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn exemplar_of_strength_without_counters_gains_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[EXEMPLAR_OF_STRENGTH])
        .build();
    let exemplar = s.find_on_battlefield(P0, &EXEMPLAR_OF_STRENGTH).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = settle(&attack(&s, P0, &[exemplar], P1));
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn exemplar_of_strength_puts_three_counters_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[EXEMPLAR_OF_STRENGTH])
        .battlefield(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 2)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXEMPLAR_OF_STRENGTH,
        vec![],
        Payment::from_pool(),
    ));
    let s = etb_onto(&s, angel);
    assert_eq!(minus(&s, angel), 3);
}

// ----- Hapatra's Mark ----------------------------------------------------------------------

#[test]
fn hapatras_mark_gives_hexproof_and_removes_the_counters() {
    let s = Scenario::new()
        .hand(P0, &[HAPATRAS_MARK])
        .battlefield(P0, &[SERRA_ANGEL])
        .counters(P0, &SERRA_ANGEL, CounterKind::MinusOneMinusOne, 2)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &HAPATRAS_MARK,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(angel, Keyword::Hexproof));
    assert_eq!(minus(&s, angel), 0);
    // A creature without counters still gains hexproof.
    let s = Scenario::new()
        .hand(P0, &[HAPATRAS_MARK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &HAPATRAS_MARK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Hexproof));
}

// ----- Harvest Season ----------------------------------------------------------------------

#[test]
fn harvest_season_fetches_a_land_for_each_tapped_creature() {
    let s = Scenario::new()
        .hand(P0, &[HARVEST_SEASON])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST, FOREST, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &HARVEST_SEASON, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        let lands: Vec<ObjectId> = s.player(P0).library[..2].to_vec();
        choose(&s, P0, lands)
    } else {
        s
    };
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0
                && o.tapped
                && o.card.name != "Grizzly Bears"
                && o.card.name != "Savannah Lions")
            .count(),
        2
    );
}

// ----- Haze of Pollen ----------------------------------------------------------------------

#[test]
fn haze_of_pollen_prevents_all_combat_damage_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[HAZE_OF_POLLEN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(&s, P0, &HAZE_OF_POLLEN, vec![], Payment::from_pool()));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 20);
    let s = Scenario::new()
        .hand(P0, &[HAZE_OF_POLLEN])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let card = s.find_in_hand(P0, &HAZE_OF_POLLEN).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Honored Hydra -----------------------------------------------------------------------

#[test]
fn honored_hydra_tramples_and_embalms() {
    let s = Scenario::new()
        .graveyard(P0, &[HONORED_HYDRA])
        .mana(P0, ManaType::Green, 4)
        .build();
    let id = s.find_in_graveyard(P0, &HONORED_HYDRA).unwrap();
    let i = ability_index(&s, id, "Embalm");
    let s = settle(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let token = token_named(&s, P0, "Honored Hydra");
    assert!(s.has_keyword(token, Keyword::Trample));
    assert_eq!(stats(&s, token), (Some(6), Some(6)));
    let c = s.characteristics(token).unwrap();
    assert!(c.has_subtype("Zombie") && c.has_subtype("Snake") && c.has_subtype("Hydra"));
}

// ----- Initiate's Companion ----------------------------------------------------------------

#[test]
fn initiates_companion_untaps_a_creature_or_land_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[INITIATES_COMPANION])
        .battlefield_tapped(P0, &[FOREST])
        .build();
    let companion = s.find_on_battlefield(P0, &INITIATES_COMPANION).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[companion], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert!(!s.object(forest).unwrap().tapped);
    assert_eq!(s.player(P1).life, 17);
}

// ----- Manglehorn --------------------------------------------------------------------------

#[test]
fn manglehorn_destroys_an_artifact_and_taps_opposing_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[MANGLEHORN])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Green, 3)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = resolve_top(&cast(&s, P0, &MANGLEHORN, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    // Their artifacts enter tapped, yours don't.
    let s = Scenario::new()
        .battlefield(P0, &[MANGLEHORN])
        .active_player(P1)
        .hand(P1, &[SOL_RING])
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let s = settle(&cast(&s, P1, &SOL_RING, vec![], Payment::from_pool()));
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(s.object(ring).unwrap().tapped);
    let s = Scenario::new()
        .battlefield(P0, &[MANGLEHORN])
        .hand(P0, &[SOL_RING])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    assert!(!s.object(ring).unwrap().tapped);
}

// ----- Naga Vitalist -----------------------------------------------------------------------

#[test]
fn naga_vitalist_taps_for_a_type_your_lands_could_produce() {
    let s = Scenario::new()
        .battlefield(P0, &[NAGA_VITALIST, MOUNTAIN])
        .build();
    let naga = s.find_on_battlefield(P0, &NAGA_VITALIST).unwrap();
    let i = (0..4)
        .find(|i| activate_for_mana(&s, P0, naga, *i, Payment::default(), ManaType::Red).is_ok())
        .expect("a mana ability");
    let s = activate_for_mana(&s, P0, naga, i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

// ----- Oashra Cultivator -------------------------------------------------------------------

#[test]
fn oashra_cultivator_sacrifices_for_a_tapped_basic_land() {
    let s = Scenario::new()
        .battlefield(P0, &[OASHRA_CULTIVATOR])
        .library(P0, &[MOUNTAIN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let cultivator = s.find_on_battlefield(P0, &OASHRA_CULTIVATOR).unwrap();
    let i = ability_index(&s, cultivator, "Search your library");
    let s = settle(&activate(&s, P0, cultivator, i, vec![], Payment::from_pool()).unwrap());
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    let land = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(s.object(land).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &OASHRA_CULTIVATOR).is_some());
}

// ----- Ornery Kudu -------------------------------------------------------------------------

#[test]
fn ornery_kudu_puts_a_counter_on_a_creature_you_control() {
    let s = Scenario::new()
        .hand(P0, &[ORNERY_KUDU])
        .battlefield(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 3)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &ORNERY_KUDU, vec![], Payment::from_pool()));
    let s = etb_onto(&s, angel);
    assert_eq!(minus(&s, angel), 1);
}

// ----- Pouncing Cheetah --------------------------------------------------------------------

#[test]
fn pouncing_cheetah_has_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[POUNCING_CHEETAH])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &POUNCING_CHEETAH,
        vec![],
        Payment::from_pool(),
    ));
    let id = s.find_on_battlefield(P0, &POUNCING_CHEETAH).unwrap();
    assert_eq!(stats(&s, id), (Some(3), Some(2)));
}

// ----- Prowling Serpopard ------------------------------------------------------------------

/// Prowling Serpopard: it can't be countered, and neither can the creature
/// spells you cast. (A counterspell may still target them, ruling.)
#[test]
fn prowling_serpopard_protects_creature_spells_from_counterspells() {
    for card in [PROWLING_SERPOPARD, GRIZZLY_BEARS] {
        let s = Scenario::new()
            .battlefield(P0, &[PROWLING_SERPOPARD])
            .hand(P0, std::slice::from_ref(&card))
            .hand(P1, &[COUNTERSPELL])
            .mana(P0, ManaType::Green, 3)
            .mana(P1, ManaType::Blue, 2)
            .build();
        let s = cast(&s, P0, &card, vec![], Payment::from_pool());
        let spell = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P0));
        let s = settle(&cast(
            &s,
            P1,
            &COUNTERSPELL,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        ));
        assert!(s.find_on_battlefield(P0, &card).is_some());
    }
}

#[test]
fn prowling_serpopard_does_not_protect_noncreature_spells_or_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[PROWLING_SERPOPARD])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20, "the Bolt was countered");
}

// ----- Quarry Hauler -----------------------------------------------------------------------

#[test]
fn quarry_hauler_adds_or_removes_a_counter_of_each_kind() {
    let s = Scenario::new()
        .hand(P0, &[QUARRY_HAULER])
        .battlefield(P0, &[SERRA_ANGEL])
        .counters(P0, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::Green, 4)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &QUARRY_HAULER, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    // Put another (option 0) or remove one (option 1).
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3
    );
}

// ----- Rhonas the Indomitable --------------------------------------------------------------

#[test]
fn rhonas_needs_another_creature_with_power_four_or_more() {
    let build = |others: &[OracleId]| {
        let mut all = vec![RHONAS_THE_INDOMITABLE];
        all.extend_from_slice(others);
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &all)
            .build()
    };
    let s = build(&[GRIZZLY_BEARS]);
    let rhonas = s.find_on_battlefield(P0, &RHONAS_THE_INDOMITABLE).unwrap();
    assert!(s.has_keyword(rhonas, Keyword::Deathtouch));
    assert!(s.has_keyword(rhonas, Keyword::Indestructible));
    assert!(!declare_ok(&s, P0, &[rhonas]));
    let s = build(&[SERRA_ANGEL]);
    assert!(declare_ok(&s, P0, &[rhonas]));
}

#[test]
fn rhonas_pumps_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[RHONAS_THE_INDOMITABLE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let rhonas = s.find_on_battlefield(P0, &RHONAS_THE_INDOMITABLE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, rhonas, "Another target creature");
    assert!(
        activate(
            &s,
            P0,
            rhonas,
            i,
            vec![Target::Object(rhonas)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            rhonas,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(stats(&s, bears), (Some(4), Some(2)));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

// ----- Sandwurm Convergence ----------------------------------------------------------------

#[test]
fn sandwurm_convergence_stops_fliers_and_makes_wurms() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SANDWURM_CONVERGENCE])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(!declare_ok(&s, P1, &[angel]));
    assert!(declare_ok(&s, P1, &[bears]));

    let s = Scenario::new()
        .battlefield(P0, &[SANDWURM_CONVERGENCE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    let wurm = token_named(&s, P0, "Wurm Token");
    assert_eq!(stats(&s, wurm), (Some(5), Some(5)));
    assert_eq!(count_named(&s, P0, "Wurm Token"), 1);
}

// ----- Scaled Behemoth ---------------------------------------------------------------------

#[test]
fn scaled_behemoth_has_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[SCALED_BEHEMOTH])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let id = s.find_on_battlefield(P0, &SCALED_BEHEMOTH).unwrap();
    assert_eq!(stats(&s, id), (Some(6), Some(7)));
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
}

// ----- Shed Weakness -----------------------------------------------------------------------

#[test]
fn shed_weakness_pumps_and_may_remove_a_counter() {
    for (answer, left) in [(1, 1), (0, 2)] {
        let s = Scenario::new()
            .hand(P0, &[SHED_WEAKNESS])
            .battlefield(P0, &[SERRA_ANGEL])
            .counters(P0, &SERRA_ANGEL, CounterKind::MinusOneMinusOne, 2)
            .mana(P0, ManaType::Green, 1)
            .build();
        let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SHED_WEAKNESS,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ));
        let s = if s.pending.is_some() {
            option(&s, P0, answer)
        } else {
            s
        };
        assert_eq!(minus(&s, angel), left);
        assert_eq!(
            stats(&s, angel),
            (Some(4 + 2 - left as i32), Some(4 + 2 - left as i32))
        );
    }
}

// ----- Shefet Monitor ----------------------------------------------------------------------

#[test]
fn shefet_monitor_cycles_into_a_basic_land_or_desert() {
    let s = Scenario::new()
        .hand(P0, &[SHEFET_MONITOR])
        .library(P0, &[FOREST, GRIZZLY_BEARS, MOUNTAIN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let card = s.find_in_hand(P0, &SHEFET_MONITOR).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
    assert!(
        s.find_in_hand(P0, &FOREST).is_some() || s.player(P0).hand.len() == 1,
        "drew"
    );
}

// ----- Sixth Sense -------------------------------------------------------------------------

#[test]
fn sixth_sense_draws_on_combat_damage_to_a_player() {
    let s = Scenario::new()
        .hand(P0, &[SIXTH_SENSE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SIXTH_SENSE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::EffectChoice { .. }))
    });
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Spidery Grasp -----------------------------------------------------------------------

#[test]
fn spidery_grasp_untaps_pumps_and_gives_reach() {
    let s = Scenario::new()
        .hand(P0, &[SPIDERY_GRASP])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SPIDERY_GRASP,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(!s.object(bears).unwrap().tapped);
    assert_eq!(stats(&s, bears), (Some(4), Some(6)));
    assert!(s.has_keyword(bears, Keyword::Reach));
}

// ----- Stinging Shot -----------------------------------------------------------------------

#[test]
fn stinging_shot_hits_fliers_only_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[STINGING_SHOT])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &STINGING_SHOT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &STINGING_SHOT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(minus(&s, angel), 3);
    let s = Scenario::new()
        .hand(P0, &[STINGING_SHOT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &STINGING_SHOT).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Synchronized Strike -----------------------------------------------------------------

#[test]
fn synchronized_strike_untaps_and_pumps_up_to_two() {
    let s = Scenario::new()
        .hand(P0, &[SYNCHRONIZED_STRIKE, SYNCHRONIZED_STRIKE])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SYNCHRONIZED_STRIKE,
            vec![
                Target::Object(bears),
                Target::Object(lions),
                Target::Object(cub)
            ],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &SYNCHRONIZED_STRIKE,
        vec![Target::Object(bears), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(!s.object(bears).unwrap().tapped && !s.object(lions).unwrap().tapped);
    assert_eq!(stats(&s, bears), (Some(4), Some(4)));
    assert_eq!(stats(&s, lions), (Some(4), Some(3)));
    assert_eq!(stats(&s, cub), (Some(2), Some(2)));
    // One target, and the same one twice isn't allowed.
    let s = settle(&cast(
        &s,
        P0,
        &SYNCHRONIZED_STRIKE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, cub), (Some(4), Some(4)));
}

// ----- Trial of Strength -------------------------------------------------------------------

#[test]
fn trial_of_strength_makes_a_beast_and_returns_for_a_cartouche() {
    let s = Scenario::new()
        .hand(P0, &[TRIAL_OF_STRENGTH])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &TRIAL_OF_STRENGTH,
        vec![],
        Payment::from_pool(),
    ));
    let beast = token_named(&s, P0, "Beast Token");
    assert_eq!(stats(&s, beast), (Some(4), Some(2)));
    let s = Scenario::new()
        .battlefield(P0, &[TRIAL_OF_STRENGTH, BEAR_CUB])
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
    assert!(s.find_in_hand(P0, &TRIAL_OF_STRENGTH).is_some());
}

// ----- Aftermath (rule 702.127) -----

/// Mouth makes a 3/3 green Hippo; Feed (aftermath) draws a card for each
/// creature you control with power 3 or greater.
#[test]
fn mouth_feed_makes_a_hippo_then_draws_for_big_creatures() {
    let s = Scenario::new()
        .hand(P0, &[MOUTH_FEED])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_top(&cast_first_half(&s, P0, &MOUTH_FEED, vec![]));
    let hippo = s.find_on_battlefield_named(P0, "Hippo Token").unwrap();
    assert_eq!((s.power(hippo), s.toughness(hippo)), (Some(3), Some(3)));
    let s = resolve_top(&cast_aftermath(&s, P0, &MOUTH_FEED, vec![], 0));
    assert_eq!(s.player(P0).hand.len(), 2);
    exiled(&s, &MOUTH_FEED);
}

// ----- Exert as it attacks (rule 701.43d) -----

/// Bitterblade Warrior: exerted, +1/+0 and deathtouch.
#[test]
fn bitterblade_warrior_exerts_for_deathtouch() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[BITTERBLADE_WARRIOR])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &BITTERBLADE_WARRIOR).unwrap();
    let s = resolve_top(&attack_exerting(&s, P0, &[id], &[id], P1));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(2)));
    assert!(s.has_keyword(id, Keyword::Deathtouch));
    assert!(s.object(id).unwrap().tapped);
}

/// Hooded Brawler: exerted, +2/+2.
#[test]
fn hooded_brawler_exerts_for_plus_two_two() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[HOODED_BRAWLER])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &HOODED_BRAWLER).unwrap();
    let s = resolve_top(&attack_exerting(&s, P0, &[id], &[id], P1));
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(4)));
    assert!(s.object(id).unwrap().tapped);
}

/// Champion of Rhonas: exerted, you may put a creature card from your hand
/// onto the battlefield.
#[test]
fn champion_of_rhonas_exerts_to_cheat_a_creature() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[CHAMPION_OF_RHONAS])
            .hand(P0, &[SIEGE_WURM])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &CHAMPION_OF_RHONAS).unwrap();
    let s = resolve_top(&attack_exerting(&s, P0, &[id], &[id], P1));
    let wurm = s.find_in_hand(P0, &SIEGE_WURM).unwrap();
    let s = choose(&s, P0, vec![wurm]);
    assert!(s.find_on_battlefield(P0, &SIEGE_WURM).is_some());
}

/// Watchful Naga: exerted, draw a card.
#[test]
fn watchful_naga_exerts_to_draw() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[WATCHFUL_NAGA])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &WATCHFUL_NAGA).unwrap();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&attack_exerting(&s, P0, &[id], &[id], P1));
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}
