//! Behaviour tests for the colourless cards of the core sets (Alpha to Core
//! Set 2021): each test puts the card in a position and checks it does what
//! its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn hand_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

fn lands(s: &GameState, p: PlayerId, card: &OracleId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.oracle_id.as_ref() == Some(card))
        .map(|o| o.id)
        .collect()
}

/// Passes until `player` is asked to declare attackers.
fn to_declare_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

fn try_attack(s: &GameState, attacker: ObjectId) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
}

#[test]
fn accorders_shield_gives_plus_zero_plus_three_and_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ACCORDERS_SHIELD, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(5)));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
}

#[test]
fn akromas_memorial_grants_its_keywords_and_protection() {
    let s = Scenario::new()
        .battlefield(P0, &[AKROMAS_MEMORIAL, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    for k in [
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::Vigilance,
        Keyword::Trample,
        Keyword::Haste,
    ] {
        assert!(s.has_keyword(bear, k), "{k:?}");
        assert!(!s.has_keyword(lions, k), "{k:?}");
    }
    // Rule 702.16b: protection from red stops a red spell targeting it.
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

#[test]
fn aladdins_ring_deals_four_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ALADDINS_RING])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let ring = s.find_on_battlefield(P0, &ALADDINS_RING).unwrap();
    let i = ability_index(&s, ring, "4 damage");
    let s = activate(
        &s,
        P0,
        ring,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    assert!(s.object(ring).unwrap().tapped);
}

#[test]
fn alchemists_vial_draws_and_stops_a_creature_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ALCHEMISTS_VIAL])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALCHEMISTS_VIAL,
        vec![],
        Payment::from_pool(),
    ));
    // The enters trigger.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(hand_size(&s, P0), 1);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let vial = s.find_on_battlefield(P0, &ALCHEMISTS_VIAL).unwrap();
    let i = ability_index(&s, vial, "can't attack or block");
    let s = activate(
        &s,
        P0,
        vial,
        i,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &ALCHEMISTS_VIAL).is_none());
    let s = resolve_top(&s);
    let s = to_declare_attackers(&s);
    assert!(try_attack(&s, bear).is_err());
}

#[test]
fn alhammarrets_archive_doubles_life_gain_and_draws_but_the_first_in_the_draw_step() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(
            P0,
            &[
                ALHAMMARRETS_ARCHIVE,
                ARCANE_ENCYCLOPEDIA,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .unknown_library(P0, 10)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    // The first card of the draw step isn't replaced.
    assert_eq!(hand_size(&s, P0), 1);
    // A second draw in the same draw step is.
    let book = s.find_on_battlefield(P0, &ARCANE_ENCYCLOPEDIA).unwrap();
    let i = ability_index(&s, book, "Draw a card");
    let mountains = lands(&s, P0, &MOUNTAIN);
    let s = activate(&s, P0, book, i, vec![], Payment::tap(&mountains)).unwrap();
    let s = resolve_top(&s);
    assert_eq!(hand_size(&s, P0), 3);
}

#[test]
fn alhammarrets_archive_doubles_draws_outside_the_draw_step() {
    let s = Scenario::new()
        .battlefield(P0, &[ALHAMMARRETS_ARCHIVE, ARCANE_ENCYCLOPEDIA])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let book = s.find_on_battlefield(P0, &ARCANE_ENCYCLOPEDIA).unwrap();
    let i = ability_index(&s, book, "Draw a card");
    let s = activate(&s, P0, book, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(hand_size(&s, P0), 2);
}

#[test]
fn alhammarrets_archive_doubles_life_gain() {
    let s = Scenario::new()
        .battlefield(P0, &[ALHAMMARRETS_ARCHIVE, ANGELS_FEATHER])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn amulet_of_kroog_prevents_the_next_one_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[AMULET_OF_KROOG, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let amulet = s.find_on_battlefield(P0, &AMULET_OF_KROOG).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let i = ability_index(&s, amulet, "Prevent the next 1");
    let s = activate(
        &s,
        P0,
        amulet,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn angels_feather_may_gain_life_when_a_white_spell_is_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGELS_FEATHER, MOUNTAIN])
        .hand(P0, &[SAVANNAH_LIONS, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).life, 21);
    // A red spell doesn't trigger it.
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    );
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn angels_feather_triggers_on_an_opponents_spell_and_can_be_declined() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGELS_FEATHER])
        .hand(P1, &[SAVANNAH_LIONS])
        .mana(P1, ManaType::White, 1)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn angels_tomb_may_become_an_angel_when_a_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGELS_TOMB])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let tomb = s.find_on_battlefield(P0, &ANGELS_TOMB).unwrap();
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = option(&resolve_top(&s), P0, 1);
    let c = s.characteristics(tomb).unwrap();
    assert!(c.types.contains(&CardType::Creature));
    assert!(c.types.contains(&CardType::Artifact));
    assert!(c.has_subtype("Angel"));
    assert_eq!(c.colors, vec![Color::White]);
    assert_eq!((s.power(tomb), s.toughness(tomb)), (Some(3), Some(3)));
    assert!(s.has_keyword(tomb, Keyword::Flying));
}

/// Angel's Tomb, rule 205.1b: "becomes a 3/3 white Angel artifact
/// creature" keeps its other card types — here the land type Toph, the
/// First Metalbender gives it.
#[test]
fn angels_tomb_keeps_its_other_types_as_an_angel() {
    let s = Scenario::new()
        .battlefield(P0, &[TOPH_THE_FIRST_METALBENDER, ANGELS_TOMB])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let tomb = s.find_on_battlefield(P0, &ANGELS_TOMB).unwrap();
    assert!(
        s.characteristics(tomb)
            .unwrap()
            .types
            .contains(&CardType::Land)
    );
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let s = option(&resolve_top(&s), P0, 1);
    let c = s.characteristics(tomb).unwrap();
    assert!(c.types.contains(&CardType::Creature));
    assert!(c.types.contains(&CardType::Artifact));
    assert!(c.types.contains(&CardType::Land), "still a land");
    assert!(c.has_subtype("Angel"));
}

#[test]
fn angels_tomb_stays_an_artifact_when_declined() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGELS_TOMB])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let tomb = s.find_on_battlefield(P0, &ANGELS_TOMB).unwrap();
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let s = option(&resolve_top(&s), P0, 0);
    let c = s.characteristics(tomb).unwrap();
    assert!(!c.types.contains(&CardType::Creature));
}

#[test]
fn ankh_of_mishra_damages_the_controller_of_an_entering_land() {
    let s = Scenario::new()
        .battlefield(P1, &[ANKH_OF_MISHRA])
        .hand(P0, &[MOUNTAIN])
        .build();
    let s = play_land(&s, P0, &MOUNTAIN);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn anvilwrought_raptor_has_flying_and_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[ANVILWROUGHT_RAPTOR])
        .build();
    let raptor = s.find_on_battlefield(P0, &ANVILWROUGHT_RAPTOR).unwrap();
    assert!(s.has_keyword(raptor, Keyword::Flying));
    assert!(s.has_keyword(raptor, Keyword::FirstStrike));
    assert_eq!((s.power(raptor), s.toughness(raptor)), (Some(2), Some(1)));
}

#[test]
fn arcane_encyclopedia_draws_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCANE_ENCYCLOPEDIA])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let book = s.find_on_battlefield(P0, &ARCANE_ENCYCLOPEDIA).unwrap();
    let i = ability_index(&s, book, "Draw a card");
    let s = resolve_top(&activate(&s, P0, book, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(hand_size(&s, P0), 1);
    assert!(s.object(book).unwrap().tapped);
}

#[test]
fn ashnods_altar_sacrifices_a_creature_for_two_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[ASHNODS_ALTAR, BEAR_CUB])
        .build();
    let altar = s.find_on_battlefield(P0, &ASHNODS_ALTAR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::from_pool()
    };
    let s = activate(&s, P0, altar, 0, vec![], pay).unwrap();
    // A mana ability: no stack.
    assert!(s.stack.is_empty());
    assert!(s.object(bear).is_none());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
    assert!(!s.object(altar).unwrap().tapped);
}

#[test]
fn ashnods_transmogrant_puts_a_counter_and_makes_it_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[ASHNODS_TRANSMOGRANT, BEAR_CUB, ANVILWROUGHT_RAPTOR])
        .build();
    let transmogrant = s.find_on_battlefield(P0, &ASHNODS_TRANSMOGRANT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let raptor = s.find_on_battlefield(P0, &ANVILWROUGHT_RAPTOR).unwrap();
    let i = ability_index(&s, transmogrant, "nonartifact creature");
    // An artifact creature can't be targeted.
    assert!(
        activate(
            &s,
            P0,
            transmogrant,
            i,
            vec![Target::Object(raptor)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = activate(
        &s,
        P0,
        transmogrant,
        i,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.object(transmogrant).is_none());
    let s = resolve_top(&s);
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let c = s.characteristics(bear).unwrap();
    assert!(c.types.contains(&CardType::Artifact));
    assert!(c.types.contains(&CardType::Creature));
    assert!(c.has_subtype("Bear"));
    // It stays an artifact after this turn.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(
        s.characteristics(bear)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
}

#[test]
fn avarice_amulet_pumps_grants_vigilance_and_an_upkeep_draw() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &AVARICE_AMULET, P0, &BEAR_CUB)
        .unknown_library(P0, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(hand_size(&s, P0), 1);
}

#[test]
fn avarice_amulet_goes_to_an_opponent_when_the_equipped_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &AVARICE_AMULET, P0, &BEAR_CUB)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let amulet = s.find_on_battlefield(P0, &AVARICE_AMULET).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.object(amulet).unwrap().controller, P1);
}

#[test]
fn bag_of_holding_exiles_discarded_cards_and_returns_them() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BAG_OF_HOLDING, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .library(P0, &[FOREST, ISLAND])
        .unknown_library(P1, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bag = s.find_on_battlefield(P0, &BAG_OF_HOLDING).unwrap();
    let loot = ability_index(&s, bag, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, bag, loot, vec![], Payment::from_pool()).unwrap());
    // The only card in hand is discarded at once; the Bag's trigger exiles it.
    assert!(s.player(P0).graveyard.len() == 1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.player(P0).graveyard.is_empty());
    exiled(&s, &FOREST);
    // Your next turn, with the Bag untapped.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let ret = ability_index(&s, bag, "Return all cards");
    let mountains = lands(&s, P0, &MOUNTAIN);
    let s = resolve_top(&activate(&s, P0, bag, ret, vec![], Payment::tap(&mountains)).unwrap());
    assert!(s.object(bag).is_none());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.exile.is_empty());
}

#[test]
fn barbed_sextant_adds_any_color_and_draws_at_the_next_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[BARBED_SEXTANT])
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let sextant = s.find_on_battlefield(P0, &BARBED_SEXTANT).unwrap();
    let s = activate_for_mana(&s, P0, sextant, 0, Payment::from_pool(), ManaType::Green).unwrap();
    assert!(s.stack.is_empty());
    assert!(s.object(sextant).is_none());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    // The next turn is the opponent's: its upkeep, you draw.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(hand_size(&s, P0), 1);
    assert_eq!(hand_size(&s, P1), 0);
}

#[test]
fn basalt_monolith_taps_for_three_and_untaps_for_three() {
    let s = Scenario::new().battlefield(P0, &[BASALT_MONOLITH]).build();
    let monolith = s.find_on_battlefield(P0, &BASALT_MONOLITH).unwrap();
    let mana = s
        .abilities_of(monolith)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate(&s, P0, monolith, mana, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 3);
    assert!(s.object(monolith).unwrap().tapped);
    let untap = ability_index(&s, monolith, "Untap this");
    let s = resolve_top(&activate(&s, P0, monolith, untap, vec![], Payment::from_pool()).unwrap());
    assert!(!s.object(monolith).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

#[test]
fn basalt_monolith_doesnt_untap_during_your_untap_step() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield_tapped(P0, &[BASALT_MONOLITH, MOUNTAIN])
        .unknown_library(P0, 2)
        .build();
    let monolith = s.find_on_battlefield(P0, &BASALT_MONOLITH).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(monolith).unwrap().tapped);
    assert!(!s.object(mountain).unwrap().tapped);
}

#[test]
fn beast_of_burden_counts_every_creature_on_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAST_OF_BURDEN, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS, SAVANNAH_LIONS])
        .build();
    let beast = s.find_on_battlefield(P0, &BEAST_OF_BURDEN).unwrap();
    // Itself included.
    assert_eq!((s.power(beast), s.toughness(beast)), (Some(4), Some(4)));
}

#[test]
fn black_lotus_adds_three_mana_of_one_color() {
    let s = Scenario::new().battlefield(P0, &[BLACK_LOTUS]).build();
    let lotus = s.find_on_battlefield(P0, &BLACK_LOTUS).unwrap();
    let s = activate_for_mana(&s, P0, lotus, 0, Payment::from_pool(), ManaType::Black).unwrap();
    assert!(s.object(lotus).is_none());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 3);
    assert_eq!(s.player(P0).mana_pool.total(), 3);
}

/// A position where P1 is active with Lightning Bolt and the mana for it.
fn p1_can_bolt(sc: Scenario) -> GameState {
    sc.active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build()
}

/// P1 casts Lightning Bolt at `target` and passes; P0 has priority.
fn p1_bolts(s: &GameState, target: Target) -> (GameState, ObjectId) {
    let s = cast(s, P1, &LIGHTNING_BOLT, vec![target], Payment::from_pool());
    let bolt = s.stack.last().unwrap().source_object();
    (act(&s, GameAction::pass(P1)), bolt)
}

/// Passes until the stack is empty.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

#[test]
fn jade_monolith_takes_the_damage_for_a_creature() {
    let s = p1_can_bolt(
        Scenario::new()
            .battlefield(P0, &[JADE_MONOLITH, BEAR_CUB])
            .mana(P0, ManaType::Colorless, 1),
    );
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let monolith = s.find_on_battlefield(P0, &JADE_MONOLITH).unwrap();
    let (s, bolt) = p1_bolts(&s, Target::Object(bear));
    let index = ability_index(&s, monolith, "deals that damage to you");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            monolith,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = choose(&s, P0, vec![bolt]);
    let s = settle(&s);
    assert_eq!(s.object(bear).unwrap().damage, 0);
    assert_eq!(s.player(P0).life, 17);
}

#[test]
fn forcefield_lets_only_one_combat_damage_through() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FORCEFIELD, FOREST])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let field = s.find_on_battlefield(P0, &FORCEFIELD).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = attack(&s, P1, &[angel], P0);
    // Rule 509.1h: a creature is unblocked only once blockers are declared.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(&s, GameAction::declare_blockers(P0, vec![]).build());
    let s = act(&s, GameAction::pass(P1));
    let index = ability_index(&s, field, "all but 1");
    let s = resolve_top(&activate(&s, P0, field, index, vec![], Payment::tap(&[forest])).unwrap());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn orbs_of_warding_prevents_one_damage_from_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ORBS_OF_WARDING])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 19);

    // A Bolt isn't a creature (P0's own Bolt may target P0).
    let s = Scenario::new()
        .battlefield(P0, &[ORBS_OF_WARDING])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17);
    assert!(
        try_cast(
            &p1_can_bolt(Scenario::new().battlefield(P0, &[ORBS_OF_WARDING])),
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        )
        .is_err(),
        "you have hexproof"
    );
}

#[test]
fn shield_of_the_avatar_prevents_one_per_creature_you_control() {
    let s = p1_can_bolt(
        Scenario::new()
            .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
            .attached(P0, &SHIELD_OF_THE_AVATAR, P0, &SERRA_ANGEL),
    );
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let (s, _) = p1_bolts(&s, Target::Object(angel));
    let s = settle(&s);
    assert_eq!(s.object(angel).unwrap().damage, 1);
}

#[test]
fn ebony_horse_untaps_and_shields_an_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EBONY_HORSE, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let horse = s.find_on_battlefield(P0, &EBONY_HORSE).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let index = ability_index(&s, horse, "Untap target attacking");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            horse,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!s.object(bear).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.pending.is_some() || s.turn.step == Step::DeclareBlockers
    });
    let s = block(&s, P1, angel, bear);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(bear).unwrap().damage, 0, "damage to it prevented");
    assert_eq!(s.object(angel).unwrap().damage, 0, "damage by it prevented");
}

fn cast_artifact(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    resolve_top(&cast_from(s, P0, id, vec![], Payment::from_pool()).unwrap())
}

fn resolve_in_p1_upkeep(s: &GameState) -> GameState {
    let s = advance_until(s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    resolve_top(&s)
}

#[test]
fn black_vise_hurts_the_chosen_opponent_for_cards_over_four() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[BLACK_VISE])
        .unknown_hand(P1, 7)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = cast_artifact(&s, &BLACK_VISE);
    let s = resolve_in_p1_upkeep(&s);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn the_rack_hurts_the_chosen_opponent_for_cards_under_three() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[THE_RACK])
        .unknown_hand(P1, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = cast_artifact(&s, &THE_RACK);
    let s = resolve_in_p1_upkeep(&s);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn cursed_rack_sets_the_chosen_players_maximum_hand_size() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 4)
        .hand(P0, &[CURSED_RACK])
        .build();
    let s = cast_artifact(&s, &CURSED_RACK);
    assert_eq!(s.max_hand_size(P1), Some(4));
    assert_eq!(s.max_hand_size(P0), Some(7));
}

#[test]
fn stuffy_doll_passes_damage_on_to_the_chosen_player() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 5)
        .hand(P0, &[STUFFY_DOLL])
        .build();
    let s = cast_artifact(&s, &STUFFY_DOLL);
    let s = option(&s, P0, 1); // P1
    let doll = s.find_on_battlefield(P0, &STUFFY_DOLL).unwrap();
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(doll)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.object(doll).is_some(), "indestructible");
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn booby_trap_explodes_when_the_chosen_player_draws_the_chosen_name() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 6)
        .hand(P0, &[BOOBY_TRAP])
        .unknown_library(P0, 3)
        .library(P1, &[LIGHTNING_BOLT, FOREST])
        .build();
    let id = s.find_in_hand(P0, &BOOBY_TRAP).unwrap();
    let s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::from_pool()).unwrap());
    // Rule 201.4a: not a basic land card name.
    assert!(
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: "Forest".into()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = name(&s, P0, "Lightning Bolt");
    let trap = s.find_on_battlefield(P0, &BOOBY_TRAP).unwrap();
    assert_eq!(s.object(trap).unwrap().chosen_player, Some(P1));
    let s = advance_until(&s, |s| s.turn.active_player == P1 && !s.stack.is_empty());
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l.contains("reveals Lightning Bolt")),
        "the chosen player reveals each card they draw"
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 10);
    assert!(s.object(trap).is_none(), "sacrificed");
}

#[test]
fn urzas_bauble_looks_at_a_random_card_and_draws_next_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[URZAS_BAUBLE])
        .hand(P1, &[BEAR_CUB, FOREST])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bauble = s.find_on_battlefield(P0, &URZAS_BAUBLE).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, bauble, 0)
            .targets(vec![Target::Player(P1)])
            .build(),
    ));
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l.contains("looks at 1 card"))
    );
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

#[test]
fn vexing_arcanix_punishes_a_wrong_name() {
    let s = Scenario::new()
        .battlefield(P0, &[VEXING_ARCANIX])
        .mana(P0, ManaType::Colorless, 3)
        .library(P1, &[ISLAND, FOREST])
        .build();
    let arcanix = s.find_on_battlefield(P0, &VEXING_ARCANIX).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, arcanix, 0)
            .targets(vec![Target::Player(P1)])
            .payment(Payment::from_pool())
            .build(),
    ));
    let s = name(&s, P1, "Forest");
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_hand(P1, &ISLAND).is_none());
}

fn is_tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

fn at_step(turn: u32, step: Step) -> impl Fn(&GameState) -> bool {
    move |s| s.turn.number == turn && s.turn.step == step
}

/// Advances to the next pending untap-step decision.
fn untap_decision(s: &GameState) -> GameState {
    advance_until(s, |s| matches!(s.pending, Some(Decision::UntapStep { .. })))
}

/// Barl's Cage: the target creature doesn't untap during its controller's
/// next untap step.
#[test]
fn barls_cage_keeps_a_creature_tapped() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .mana(P0, ManaType::Colorless, 3)
        .battlefield(P0, &[BARLS_CAGE])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cage = s.find_on_battlefield(P0, &BARLS_CAGE).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cage,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, at_step(2, Step::Upkeep));
    assert!(is_tapped(&s, bear));
    let s = advance_until(&s, at_step(4, Step::Upkeep));
    assert!(!is_tapped(&s, bear));
}

/// Lead Golem: after it attacks, it skips its controller's next untap.
#[test]
fn lead_golem_doesnt_untap_after_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LEAD_GOLEM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let golem = s.find_on_battlefield(P0, &LEAD_GOLEM).unwrap();
    let s = resolve_top(&attack(&s, P0, &[golem], P1));
    let s = advance_until(&s, at_step(3, Step::Upkeep));
    assert!(is_tapped(&s, golem));
    let s = advance_until(&s, at_step(5, Step::Upkeep));
    assert!(!is_tapped(&s, golem));
}

/// Amber Prison: its controller may keep it tapped; the permanent it tapped
/// stays tapped for as long as it does, and untaps once it untaps.
#[test]
fn amber_prison_holds_a_permanent_while_it_stays_tapped() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .mana(P0, ManaType::Colorless, 4)
        .battlefield(P0, &[AMBER_PRISON])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let prison = s.find_on_battlefield(P0, &AMBER_PRISON).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            prison,
            1,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, at_step(2, Step::Upkeep));
    assert!(is_tapped(&s, bear));
    // P0 keeps the Prison tapped: the Bear stays locked.
    let s = untap_decision(&s);
    let kept = choose(&s, P0, vec![]);
    let kept = advance_until(&kept, at_step(4, Step::Upkeep));
    assert!(is_tapped(&kept, prison) && is_tapped(&kept, bear));
    // Untapping it ends the effect.
    let freed = choose(&s, P0, vec![prison]);
    let freed = advance_until(&freed, at_step(4, Step::Upkeep));
    assert!(!is_tapped(&freed, bear));
}

/// Ashnod's Battle Gear and Tawnos's Weaponry: the bonus lasts for as long
/// as the artifact remains tapped.
#[test]
fn battle_gear_and_weaponry_last_while_tapped() {
    for (gear, power, toughness) in [(ASHNODS_BATTLE_GEAR, 2, -2), (TAWNOSS_WEAPONRY, 1, 1)] {
        let s = Scenario::new()
            .step(Step::PrecombatMain)
            .mana(P0, ManaType::Colorless, 2)
            .battlefield(P0, &[gear.clone(), SERRA_ANGEL])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let artifact = s.find_on_battlefield(P0, &gear).unwrap();
        let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
        let s = resolve_top(
            &activate(
                &s,
                P0,
                artifact,
                1,
                vec![Target::Object(angel)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert_eq!(s.power(angel), Some(4 + power));
        assert_eq!(s.toughness(angel), Some(4 + toughness));
        let s = advance_until(&s, at_step(2, Step::End));
        assert_eq!(s.power(angel), Some(4 + power), "past the turn");
        let s = untap_decision(&s);
        let s = choose(&s, P0, vec![artifact]);
        assert_eq!(s.power(angel), Some(4));
    }
}

/// Ice Floe: taps a creature without flying attacking its controller; it
/// stays tapped while the Floe does.
#[test]
fn ice_floe_holds_an_attacker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ICE_FLOE])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let floe = s.find_on_battlefield(P0, &ICE_FLOE).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P1, &[bear, angel], P0);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        activate(
            &s,
            P0,
            floe,
            1,
            vec![Target::Object(angel)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            floe,
            1,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(is_tapped(&s, bear));
    let s = untap_decision(&s);
    let s = choose(&s, P0, vec![]);
    let s = advance_until(&s, at_step(3, Step::Upkeep));
    assert!(is_tapped(&s, bear), "the Floe stayed tapped");
}

/// Winter Orb: while it's untapped, a player untaps only one land; tapped,
/// it limits nothing.
#[test]
fn winter_orb_limits_untapping_lands_while_untapped() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P1, &[WINTER_ORB])
        .battlefield_tapped(P0, &[FOREST, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = untap_decision(&s);
    let s = choose(&s, P0, vec![forests[0]]);
    assert!(!is_tapped(&s, forests[0]) && is_tapped(&s, forests[1]));
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield_tapped(P1, &[WINTER_ORB])
        .battlefield_tapped(P0, &[FOREST, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, at_step(2, Step::Upkeep));
    assert!(forests.iter().all(|f| !is_tapped(&s, *f)));
}

/// Static Orb: at most two permanents untap.
#[test]
fn static_orb_untaps_at_most_two_permanents() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P1, &[STATIC_ORB])
        .battlefield_tapped(P0, &[FOREST, FOREST, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = untap_decision(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forests[0], forests[1], bear]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![forests[0], bear]);
    assert!(!is_tapped(&s, bear) && is_tapped(&s, forests[1]));
}

/// Storm Cauldron: every player gets a second land drop; a land tapped for
/// mana (by anyone) returns to its owner's hand, through the stack.
#[test]
fn storm_cauldron_bounces_tapped_lands_and_allows_two_drops() {
    let s = Scenario::new()
        .battlefield(P0, &[STORM_CAULDRON])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[FOREST, SWAMP, ISLAND])
        .active_player(P1)
        .build();
    let s = play_land(&play_land(&s, P1, &FOREST), P1, &SWAMP);
    let third = s.find_in_hand(P1, &ISLAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P1, third).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "two lands, not three"
    );
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = activate(&s, P1, mountain, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P1).mana_pool.total(), 1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &MOUNTAIN).is_some());
}

/// Storage Matrix: the player untaps only permanents of one chosen type.
#[test]
fn storage_matrix_untaps_one_type() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P1, &[STORAGE_MATRIX])
        .battlefield_tapped(P0, &[FOREST, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = untap_decision(&s);
    let s = choose(&s, P0, vec![bear]);
    assert!(!is_tapped(&s, bear) && is_tapped(&s, forest));
}

/// Time Vault: it enters tapped and doesn't untap; its controller may skip
/// a turn to untap it, then take an extra turn with it.
#[test]
fn time_vault_trades_a_skipped_turn_for_an_extra_one() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[TIME_VAULT])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let s = cast(&s, P0, &TIME_VAULT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let vault = s.find_on_battlefield(P0, &TIME_VAULT).unwrap();
    assert!(is_tapped(&s, vault), "it enters tapped");
    // P1's turn 2, then P0 would begin turn 3: they skip it.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::MaySkipTurn { player: P0, .. }))
    });
    let s = option(&s, P0, 1);
    let s = advance_until(&s, |s| s.priority.is_some());
    assert_eq!(s.turn.active_player, P1);
    assert!(!is_tapped(&s, vault), "untapped as that turn began");
    // On P0's next turn, the Vault gives an extra turn.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let tap = ability_index(&s, vault, "Take an extra turn");
    let s = resolve_top(&activate(&s, P0, vault, tap, vec![], Payment::default()).unwrap());
    assert_eq!(s.turn.extra_turns.len(), 1);
}

/// Elkin Bottle: the exiled card may be played until P0's next upkeep.
#[test]
fn elkin_bottle_permission_lasts_until_your_next_upkeep() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .mana(P0, ManaType::Colorless, 3)
        .battlefield(P0, &[ELKIN_BOTTLE])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let bottle = s.find_on_battlefield(P0, &ELKIN_BOTTLE).unwrap();
    let s = resolve_top(&activate(&s, P0, bottle, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.play_permissions.len(), 1);
    let s = advance_until(&s, at_step(2, Step::End));
    assert_eq!(s.play_permissions.len(), 1);
    let s = advance_until(&s, at_step(3, Step::Upkeep));
    assert!(s.play_permissions.is_empty());
}

// ----- Combat -----

#[test]
fn bonded_construct_cant_attack_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BONDED_CONSTRUCT, BEAR_CUB])
        .build();
    let construct = s.find_on_battlefield(P0, &BONDED_CONSTRUCT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let alone = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: construct,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(alone.is_err());
    let s = attack(&s, P0, &[construct, bear], P1);
    assert!(s.object(construct).unwrap().is_attacking());
}

#[test]
fn phyrexian_colossus_needs_three_blockers_and_untaps_for_8_life() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PHYREXIAN_COLOSSUS])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .build();
    let colossus = s.find_on_battlefield(P0, &PHYREXIAN_COLOSSUS).unwrap();
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = attack(&s, P0, &[colossus], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let declare = |n: usize| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                bears[..n]
                    .iter()
                    .map(|b| BlockDeclaration {
                        blocker: *b,
                        attacker: colossus,
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(2).is_err());
    assert!(declare(3).is_ok());
    // Pay 8 life: untap it.
    let s = Scenario::new()
        .battlefield_tapped(P0, &[PHYREXIAN_COLOSSUS])
        .build();
    let colossus = s.find_on_battlefield(P0, &PHYREXIAN_COLOSSUS).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, colossus, ability_index(&s, colossus, "Untap")).build(),
    ));
    assert!(!s.object(colossus).unwrap().tapped);
    assert_eq!(s.player(P0).life, 12);
}

/// Cursed Totem: "Activated abilities of creatures can't be activated."
/// Mana abilities included.
#[test]
fn cursed_totem_stops_creatures_mana_abilities() {
    let s = Scenario::new()
        .battlefield(P1, &[CURSED_TOTEM])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert!(activate(&s, P0, elves, 0, vec![], Payment::from_pool()).is_err());
}

/// Phyrexian Revoker: "Activated abilities of sources with the chosen name
/// can't be activated." Mana abilities included.
#[test]
fn phyrexian_revoker_stops_the_named_sources_mana_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[PHYREXIAN_REVOKER])
        .battlefield(P1, &[GILDED_LOTUS])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PHYREXIAN_REVOKER,
        vec![],
        Payment::tap(&forests),
    ));
    enter_choice_for(&s, &PHYREXIAN_REVOKER);
    let s = name(&s, P0, "Gilded Lotus");
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let lotus = s.find_on_battlefield(P1, &GILDED_LOTUS).unwrap();
    let lotus_mana = apply(
        &s,
        GameAction::activate(P1, lotus, 0)
            .mana_choice(ManaType::Red)
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(lotus_mana.is_err());
}

/// Coral Helm: "{3}, Discard a card at random: Target creature gets +2/+2
/// until end of turn."
#[test]
fn coral_helm_discards_at_random() {
    let s = Scenario::new()
        .battlefield(P0, &[CORAL_HELM, BEAR_CUB])
        .hand(P0, &[FOREST, PLAINS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let helm = s.find_on_battlefield(P0, &CORAL_HELM).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = activate(
        &s,
        P0,
        helm,
        0,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(resolve_top(&s).power(cub), Some(4));
}

/// Slate of Ancestry: "{4}, {T}, Discard your hand: Draw a card for each
/// creature you control."
#[test]
fn slate_of_ancestry_discards_the_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[SLATE_OF_ANCESTRY, BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[FOREST, PLAINS, MOUNTAIN])
        .library(P0, &[FOREST; 5])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let slate = s.find_on_battlefield(P0, &SLATE_OF_ANCESTRY).unwrap();
    let s = activate(&s, P0, slate, 0, vec![], Payment::from_pool()).unwrap();
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(resolve_top(&s).player(P0).hand.len(), 2);
}

/// Jandor's Ring: "{2}, {T}, Discard the last card you drew this turn:
/// Draw a card."
#[test]
fn jandors_ring_needs_the_last_card_drawn() {
    let s = Scenario::new()
        .battlefield(P0, &[JANDORS_RING])
        .hand(P0, &[PLAINS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ring = s.find_on_battlefield(P0, &JANDORS_RING).unwrap();
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(plains)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, ring, 0, vec![], payment).is_err(),
        "the Plains wasn't drawn this turn"
    );
}

/// Black Mana Battery: "{T}, Remove any number of charge counters from this
/// artifact: Add {B}, then add an additional {B} for each charge counter
/// removed this way."
#[test]
fn black_mana_battery_adds_one_more_than_the_counters_removed() {
    let s = Scenario::new()
        .battlefield(P0, &[BLACK_MANA_BATTERY])
        .counters(
            P0,
            &BLACK_MANA_BATTERY,
            CounterKind::Named("charge".into()),
            3,
        )
        .build();
    let battery = s.find_on_battlefield(P0, &BLACK_MANA_BATTERY).unwrap();
    let s = apply(
        &s,
        GameAction::activate(P0, battery, 1)
            .mana_choice(ManaType::Black)
            .x(2)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 3);
}

/// Mage-Ring Network: "{T}, Remove any number of storage counters from this
/// land: Add {C} for each storage counter removed this way", while paying.
#[test]
fn mage_ring_network_pays_with_its_storage_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGE_RING_NETWORK])
        .counters(
            P0,
            &MAGE_RING_NETWORK,
            CounterKind::Named("storage".into()),
            3,
        )
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let network = s.find_on_battlefield(P0, &MAGE_RING_NETWORK).unwrap();
    let payment = Payment {
        mana_sources: vec![ManaSource::new(network, 2, None)],
        additional: vec![AdditionalCost::ManaAbilityX {
            source: network,
            ability: 2,
            x: 1,
        }],
        ..Payment::default()
    };
    let s = cast(&s, P0, &BEAR_CUB, vec![], payment);
    assert_eq!(s.stack.len(), 1);
}

/// Armageddon Clock: "{4}: Remove a doom counter from this artifact. Any
/// player may activate this ability but only during any upkeep step."
#[test]
fn armageddon_clock_is_defused_by_any_player_during_upkeep() {
    let doom = CounterKind::Named("doom".into());
    let board = |step| {
        Scenario::new()
            .active_player(P1)
            .step(step)
            .battlefield(P0, &[ARMAGEDDON_CLOCK])
            .counters(P0, &ARMAGEDDON_CLOCK, doom.clone(), 2)
            .mana(P1, ManaType::Colorless, 4)
            .build()
    };
    let s = board(Step::PrecombatMain);
    let clock = s.find_on_battlefield(P0, &ARMAGEDDON_CLOCK).unwrap();
    assert!(activate(&s, P1, clock, 2, vec![], Payment::from_pool()).is_err());
    let s = board(Step::Upkeep);
    let clock = s.find_on_battlefield(P0, &ARMAGEDDON_CLOCK).unwrap();
    let s = resolve_top(&activate(&s, P1, clock, 2, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.object(clock).unwrap().counter(&doom), 1);
}

/// Chromatic Orrery: "You may spend mana as though it were mana of any
/// color. {T}: Add {C}{C}{C}{C}{C}."
#[test]
fn chromatic_orrery_pays_colored_costs_with_colorless_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[CHROMATIC_ORRERY])
        .hand(P0, &[SERRA_ANGEL])
        .build();
    let orrery = s.find_on_battlefield(P0, &CHROMATIC_ORRERY).unwrap();
    let payment = Payment {
        mana_sources: vec![ManaSource::new(orrery, 1, None)],
        ..Payment::default()
    };
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], payment);
    assert_eq!(
        s.stack.len(),
        1,
        "{{3}}{{W}}{{W}} paid with {{C}}{{C}}{{C}}{{C}}{{C}}"
    );
}

/// Sunglasses of Urza: "You may spend white mana as though it were red
/// mana."
#[test]
fn sunglasses_of_urza_spend_white_as_red() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNGLASSES_OF_URZA, PLAINS, PLAINS])
        .hand(P0, &[EXPRESSIVE_FIREDANCER])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = cast(
        &s,
        P0,
        &EXPRESSIVE_FIREDANCER,
        vec![],
        Payment::tap(&plains),
    );
    assert_eq!(s.stack.len(), 1);
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// How many exiled cards `p` owns.
fn exiled_by(s: &GameState, p: PlayerId) -> usize {
    s.exile
        .iter()
        .filter(|id| s.object(**id).is_some_and(|o| o.owner == p))
        .count()
}

#[test]
fn bottle_gnomes_sacrifices_for_three_life() {
    let s = Scenario::new().battlefield(P0, &[BOTTLE_GNOMES]).build();
    let gnomes = s.find_on_battlefield(P0, &BOTTLE_GNOMES).unwrap();
    let i = ability_index(&s, gnomes, "gain 3 life");
    let s = resolve_top(&activate(&s, P0, gnomes, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(gnomes).is_none());
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn bottle_of_suleiman_makes_a_djinn_or_deals_five_damage() {
    let (mut won, mut lost) = (false, false);
    for seed in 0..16 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[BOTTLE_OF_SULEIMAN])
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let bottle = s.find_on_battlefield(P0, &BOTTLE_OF_SULEIMAN).unwrap();
        let i = ability_index(&s, bottle, "Flip a coin");
        let s = resolve_top(&activate(&s, P0, bottle, i, vec![], Payment::from_pool()).unwrap());
        assert!(s.object(bottle).is_none());
        let djinns = tokens_named(&s, P0, "Djinn Token");
        if let [djinn] = djinns[..] {
            won = true;
            assert_eq!(s.player(P0).life, 20);
            assert_eq!((s.power(djinn), s.toughness(djinn)), (Some(5), Some(5)));
            assert!(s.has_keyword(djinn, Keyword::Flying));
            let c = s.characteristics(djinn).unwrap();
            assert!(c.has_type(CardType::Artifact) && c.has_subtype("Djinn"));
            assert!(c.colors.is_empty());
        } else {
            lost = true;
            assert!(djinns.is_empty());
            assert_eq!(s.player(P0).life, 15);
        }
    }
    assert!(won && lost, "both outcomes over 16 seeds");
}

#[test]
fn brass_man_stays_tapped_unless_you_pay_at_upkeep() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield_tapped(P0, &[BRASS_MAN, MOUNTAIN])
        .unknown_library(P0, 2)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let man = s.find_on_battlefield(P0, &BRASS_MAN).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    // It didn't untap in the untap step; the Mountain did.
    assert!(s.object(man).unwrap().tapped);
    assert!(!s.object(mountain).unwrap().tapped);
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::tap(&[mountain])));
    assert!(!paid.object(man).unwrap().tapped);
    let declined = pay(&s, P0, None);
    assert!(declined.object(man).unwrap().tapped);
}

#[test]
fn brass_herald_takes_every_revealed_creature_of_the_chosen_type_and_pumps_them() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BRASS_HERALD])
        .library(
            P0,
            &[BEAR_CUB, SAVANNAH_LIONS, BEAR_CUB, MOUNTAIN, LIGHTNING_BOLT],
        )
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &BRASS_HERALD, vec![], Payment::from_pool()));
    let s = name(&s, P0, "Bear");
    let herald = s.find_on_battlefield(P0, &BRASS_HERALD).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Creatures of the chosen type get +1/+1; the Herald is a Golem.
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert_eq!(s.power(herald), Some(2));
    // "All" leaves no choice: both Bear Cubs go to the hand.
    let s = resolve_top(&s);
    assert_eq!(hand_size(&s, P0), 2);
    assert!(
        s.player(P0)
            .hand
            .iter()
            .all(|id| s.object(*id).unwrap().card.name == "Bear Cub")
    );
    // The Lions and the Mountain go on the bottom in the order chosen.
    let rest: Vec<ObjectId> = match &s.pending {
        Some(Decision::EffectChoice {
            choice:
                EffectChoice::OrderCards {
                    cards,
                    bottom: true,
                },
            ..
        }) => cards.clone(),
        other => panic!("expected an order, got {other:?}"),
    };
    let lions = rest
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Savannah Lions")
        .unwrap();
    let mountain = rest.iter().copied().find(|id| *id != lions).unwrap();
    let s = choose(&s, P0, vec![mountain, lions]);
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 3);
    assert_eq!(s.object(library[0]).unwrap().card.name, "Lightning Bolt");
    assert_eq!(s.object(library[1]).unwrap().card.name, "Mountain");
    assert_eq!(s.object(library[2]).unwrap().card.name, "Savannah Lions");
}

#[test]
fn brawlers_plate_gives_plus_two_plus_two_and_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &BRAWLERS_PLATE, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Trample));
}

#[test]
fn brittle_effigy_exiles_itself_and_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BRITTLE_EFFIGY])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let effigy = s.find_on_battlefield(P0, &BRITTLE_EFFIGY).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, effigy, "Exile target creature");
    let s = activate(
        &s,
        P0,
        effigy,
        i,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    // The cost exiles it.
    assert!(s.object(effigy).is_none());
    assert_eq!(exiled_by(&s, P0), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(exiled_by(&s, P1), 1);
}

#[test]
fn bronze_sable_is_a_two_one_artifact_creature() {
    let s = Scenario::new().battlefield(P0, &[BRONZE_SABLE]).build();
    let sable = s.find_on_battlefield(P0, &BRONZE_SABLE).unwrap();
    assert_eq!((s.power(sable), s.toughness(sable)), (Some(2), Some(1)));
    assert!(
        s.characteristics(sable)
            .unwrap()
            .has_type(CardType::Artifact)
    );
}

fn festering_newt() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-festering-newt"),
        "Festering Newt",
        "{B}",
        &["Salamander"],
        1,
        1,
    )
}

#[test]
fn bubbling_cauldron_sacrifices_a_creature_for_four_life() {
    let s = Scenario::new()
        .battlefield(P0, &[BUBBLING_CAULDRON, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let cauldron = s.find_on_battlefield(P0, &BUBBLING_CAULDRON).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let sac = |source| Payment {
        additional: vec![AdditionalCost::Sacrifice(source)],
        ..Payment::from_pool()
    };
    // Only a Festering Newt pays for the second ability.
    let newt = ability_index(&s, cauldron, "Festering Newt");
    assert!(activate(&s, P0, cauldron, newt, vec![], sac(bear)).is_err());
    let i = ability_index(&s, cauldron, "You gain 4 life");
    let s = resolve_top(&activate(&s, P0, cauldron, i, vec![], sac(bear)).unwrap());
    assert!(s.object(bear).is_none());
    assert!(s.object(cauldron).unwrap().tapped);
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn bubbling_cauldron_drains_four_for_a_festering_newt() {
    let s = Scenario::new()
        .battlefield(P0, &[BUBBLING_CAULDRON])
        .permanent(P0, festering_newt())
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let cauldron = s.find_on_battlefield(P0, &BUBBLING_CAULDRON).unwrap();
    let newt = s
        .permanents()
        .find(|o| o.card.name == "Festering Newt")
        .unwrap()
        .id;
    let i = ability_index(&s, cauldron, "Festering Newt");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(newt)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, cauldron, i, vec![], pay).unwrap());
    assert!(s.object(newt).is_none());
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn caltrops_deals_one_damage_to_each_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[CALTROPS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[bear, lions], P1);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert!(s.object(lions).is_none());
    assert_eq!(s.object(bear).unwrap().damage, 1);
}

fn plus_one_zero(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::power_toughness(1, 0))
}

/// Clockwork Beast: in its controller's upkeep, {X}, {T} puts up to X
/// +1/+0 counters on it, the number chosen as it resolves, never taking
/// the total past seven.
#[test]
fn clockwork_beast_winds_up_to_seven_counters() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[CLOCKWORK_BEAST])
        .counters(P0, &CLOCKWORK_BEAST, CounterKind::power_toughness(1, 0), 3)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let beast = s.find_on_battlefield(P0, &CLOCKWORK_BEAST).unwrap();
    assert_eq!(s.power(beast), Some(3));
    let index = ability_index(&s, beast, "Put up to X");
    let s = act(
        &s,
        GameAction::activate(P0, beast, index)
            .x(5)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Number {
                min: 0,
                max: Some(4),
                ..
            },
            ..
        })
    ));
    let s = option(&s, P0, 4);
    assert_eq!(plus_one_zero(&s, beast), 7);
    assert_eq!(s.power(beast), Some(7));
}

/// Clockwork Beast: only during its controller's upkeep.
#[test]
fn clockwork_beast_winds_only_during_your_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOCKWORK_BEAST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let beast = s.find_on_battlefield(P0, &CLOCKWORK_BEAST).unwrap();
    let index = ability_index(&s, beast, "Put up to X");
    let r = apply(
        &s,
        GameAction::activate(P0, beast, index)
            .x(1)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err());
}

/// Clockwork Avian: at end of combat, having attacked, it loses a +1/+0
/// counter.
#[test]
fn clockwork_avian_loses_a_counter_after_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CLOCKWORK_AVIAN, CLOCKWORK_STEED])
        .counters(P0, &CLOCKWORK_AVIAN, CounterKind::power_toughness(1, 0), 4)
        .counters(P0, &CLOCKWORK_STEED, CounterKind::power_toughness(1, 0), 4)
        .build();
    let avian = s.find_on_battlefield(P0, &CLOCKWORK_AVIAN).unwrap();
    let steed = s.find_on_battlefield(P0, &CLOCKWORK_STEED).unwrap();
    let s = attack(&s, P0, &[avian], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    assert_eq!(s.stack.len(), 1, "only the one that attacked");
    let s = resolve_top(&s);
    assert_eq!(plus_one_zero(&s, avian), 3);
    assert_eq!(plus_one_zero(&s, steed), 4);
}

/// Clockwork Steed: artifact creatures can't block it; others can.
#[test]
fn clockwork_steed_cant_be_blocked_by_artifact_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CLOCKWORK_STEED])
        .battlefield(P1, &[CLOCKWORK_BEAST, BEAR_CUB])
        .build();
    let steed = s.find_on_battlefield(P0, &CLOCKWORK_STEED).unwrap();
    let beast = s.find_on_battlefield(P1, &CLOCKWORK_BEAST).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[steed], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let declare = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: steed,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(beast).is_err());
    assert!(declare(bear).is_ok());
}

#[test]
fn celestial_prism_turns_two_mana_into_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[CELESTIAL_PRISM])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let prism = s.find_on_battlefield(P0, &CELESTIAL_PRISM).unwrap();
    let s = activate_for_mana(&s, P0, prism, 0, Payment::from_pool(), ManaType::Blue).unwrap();
    assert!(s.stack.is_empty());
    assert!(s.object(prism).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

/// Chaos Wand activated at an opponent whose library is Bear Cub,
/// Lightning Bolt, Savannah Lions (top first), resolved up to the cast.
fn chaos_wand_position() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[CHAOS_WAND])
        .library(P1, &[BEAR_CUB, LIGHTNING_BOLT, SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let wand = s.find_on_battlefield(P0, &CHAOS_WAND).unwrap();
    let i = ability_index(&s, wand, "Target opponent exiles");
    resolve_top(
        &activate(
            &s,
            P0,
            wand,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

#[test]
fn chaos_wand_casts_the_opponents_instant_for_free() {
    let s = chaos_wand_position();
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, free: true, optional: true, .. },
            ..
        }) if card == bolt
    ));
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    // The Bear Cub went to the bottom; the Lions stayed on top.
    let library = &s.player(P1).library;
    assert_eq!(library.len(), 2);
    assert_eq!(s.object(library[0]).unwrap().card.name, "Savannah Lions");
    assert_eq!(s.object(library[1]).unwrap().card.name, "Bear Cub");
    assert_eq!(exiled_by(&s, P1), 0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    // It's the opponent's card: it goes to their graveyard.
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

#[test]
fn chaos_wand_declined_puts_every_exiled_card_on_the_bottom() {
    let s = chaos_wand_position();
    let s = option(&s, P0, 0);
    assert!(s.stack.is_empty());
    assert_eq!(exiled_by(&s, P1), 0);
    let library = &s.player(P1).library;
    assert_eq!(library.len(), 3);
    assert_eq!(s.object(library[0]).unwrap().card.name, "Savannah Lions");
}

#[test]
fn charcoal_diamond_enters_tapped_and_taps_for_black() {
    let s = Scenario::new()
        .hand(P0, &[CHARCOAL_DIAMOND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHARCOAL_DIAMOND,
        vec![],
        Payment::from_pool(),
    ));
    let diamond = s.find_on_battlefield(P0, &CHARCOAL_DIAMOND).unwrap();
    assert!(s.object(diamond).unwrap().tapped);
    let s = Scenario::new().battlefield(P0, &[CHARCOAL_DIAMOND]).build();
    let diamond = s.find_on_battlefield(P0, &CHARCOAL_DIAMOND).unwrap();
    let mana = s
        .abilities_of(diamond)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate(&s, P0, diamond, mana, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
}

#[test]
fn chief_of_the_foundry_pumps_your_other_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[CHIEF_OF_THE_FOUNDRY, BRONZE_SABLE, BEAR_CUB])
        .battlefield(P1, &[BRONZE_SABLE])
        .build();
    let chief = s.find_on_battlefield(P0, &CHIEF_OF_THE_FOUNDRY).unwrap();
    let sable = s.find_on_battlefield(P0, &BRONZE_SABLE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BRONZE_SABLE).unwrap();
    assert_eq!((s.power(sable), s.toughness(sable)), (Some(3), Some(2)));
    assert_eq!((s.power(chief), s.toughness(chief)), (Some(2), Some(3)));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(theirs), Some(2));
}

#[test]
fn chimeric_staff_becomes_an_x_x_construct_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CHIMERIC_STAFF])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let staff = s.find_on_battlefield(P0, &CHIMERIC_STAFF).unwrap();
    assert!(!s.is_creature(staff));
    let i = ability_index(&s, staff, "X/X Construct");
    let s = resolve_top(&activate_x(&s, P0, staff, i, vec![], Payment::from_pool(), 3).unwrap());
    assert!(s.is_creature(staff));
    assert_eq!((s.power(staff), s.toughness(staff)), (Some(3), Some(3)));
    let c = s.characteristics(staff).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_subtype("Construct"));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!s.is_creature(staff));
}

#[test]
fn chromatic_star_adds_any_color_and_draws_when_it_goes_to_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[CHROMATIC_STAR])
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 2)
        .build();
    let star = s.find_on_battlefield(P0, &CHROMATIC_STAR).unwrap();
    let s = activate_for_mana(&s, P0, star, 0, Payment::from_pool(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    // The graveyard trigger uses the stack.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(hand_size(&s, P0), 1);
}

/// Casts Chrome Replicator next to `battlefield` and resolves it and its
/// trigger, if it triggers.
fn cast_chrome_replicator(battlefield: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, battlefield)
        .hand(P0, &[CHROME_REPLICATOR])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHROME_REPLICATOR,
        vec![],
        Payment::from_pool(),
    ));
    if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    }
}

#[test]
fn chrome_replicator_makes_a_construct_with_two_permanents_sharing_a_name() {
    let s = cast_chrome_replicator(&[BRONZE_SABLE, BRONZE_SABLE]);
    let constructs = tokens_named(&s, P0, "Construct Token");
    assert_eq!(constructs.len(), 1);
    let c = constructs[0];
    assert_eq!((s.power(c), s.toughness(c)), (Some(4), Some(4)));
    assert!(s.characteristics(c).unwrap().has_type(CardType::Artifact));
}

#[test]
fn chrome_replicator_ignores_lands_and_different_names() {
    let s = cast_chrome_replicator(&[BRONZE_SABLE, BEAR_CUB, MOUNTAIN, MOUNTAIN]);
    assert!(s.stack.is_empty());
    assert!(tokens_named(&s, P0, "Construct Token").is_empty());
}

#[test]
fn chronomaton_grows_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[CHRONOMATON])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let c = s.find_on_battlefield(P0, &CHRONOMATON).unwrap();
    let i = ability_index(&s, c, "+1/+1 counter");
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(c).unwrap().tapped);
    assert_eq!((s.power(c), s.toughness(c)), (Some(2), Some(2)));
}

#[test]
fn citanul_flute_finds_a_creature_with_mana_value_x_or_less() {
    let s = Scenario::new()
        .battlefield(P0, &[CITANUL_FLUTE])
        .library(P0, &[CHROME_REPLICATOR, BEAR_CUB, MOUNTAIN, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let flute = s.find_on_battlefield(P0, &CITANUL_FLUTE).unwrap();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, flute, "Search your library");
    let s = resolve_top(&activate_x(&s, P0, flute, i, vec![], Payment::from_pool(), 2).unwrap());
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![bear]),
        other => panic!("expected a card choice, got {other:?}"),
    }
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

#[test]
fn clay_statue_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[CLAY_STATUE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let statue = s.find_on_battlefield(P0, &CLAY_STATUE).unwrap();
    let i = ability_index(&s, statue, "Regenerate");
    let s = resolve_top(&activate(&s, P0, statue, i, vec![], Payment::from_pool()).unwrap());
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(statue)],
        Payment::from_pool(),
    ));
    assert!(s.object(statue).unwrap().tapped);
    assert_eq!(s.object(statue).unwrap().damage, 0);
}

#[test]
fn clock_of_omens_taps_two_artifacts_to_untap_one() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOCK_OF_OMENS, CRYSTAL_BALL])
        .battlefield_tapped(P0, &[BASALT_MONOLITH])
        .build();
    let clock = s.find_on_battlefield(P0, &CLOCK_OF_OMENS).unwrap();
    let ball = s.find_on_battlefield(P0, &CRYSTAL_BALL).unwrap();
    let monolith = s.find_on_battlefield(P0, &BASALT_MONOLITH).unwrap();
    let i = ability_index(&s, clock, "Untap target artifact");
    let tap = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    // The tapped Monolith can't help pay.
    assert!(
        activate(
            &s,
            P0,
            clock,
            i,
            vec![Target::Object(monolith)],
            tap(vec![clock, monolith])
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            clock,
            i,
            vec![Target::Object(monolith)],
            tap(vec![clock, ball]),
        )
        .unwrap(),
    );
    assert!(!s.object(monolith).unwrap().tapped);
    assert!(s.object(clock).unwrap().tapped);
    assert!(s.object(ball).unwrap().tapped);
}

#[test]
fn coat_of_arms_counts_other_creatures_sharing_a_type() {
    let s = Scenario::new()
        .battlefield(P0, &[COAT_OF_ARMS, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    // Two other Bears, whoever controls them.
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(2), Some(1)));
}

#[test]
fn colossus_hammer_gives_plus_ten_and_takes_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[DANCING_SCIMITAR])
        .attached(P0, &COLOSSUS_HAMMER, P0, &DANCING_SCIMITAR)
        .build();
    let scimitar = s.find_on_battlefield(P0, &DANCING_SCIMITAR).unwrap();
    assert_eq!(
        (s.power(scimitar), s.toughness(scimitar)),
        (Some(11), Some(15))
    );
    assert!(!s.has_keyword(scimitar, Keyword::Flying));
}

#[test]
fn colossus_of_sardia_untaps_only_during_your_upkeep() {
    let position = |step| {
        Scenario::new()
            .step(step)
            .battlefield_tapped(P0, &[COLOSSUS_OF_SARDIA])
            .mana(P0, ManaType::Colorless, 9)
            .build()
    };
    let s = position(Step::Upkeep);
    let colossus = s.find_on_battlefield(P0, &COLOSSUS_OF_SARDIA).unwrap();
    assert!(s.has_keyword(colossus, Keyword::Trample));
    let i = ability_index(&s, colossus, "Untap this creature");
    let s = resolve_top(&activate(&s, P0, colossus, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.object(colossus).unwrap().tapped);
    let s = position(Step::PrecombatMain);
    assert!(activate(&s, P0, colossus, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn colossus_of_sardia_doesnt_untap_during_your_untap_step() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield_tapped(P0, &[COLOSSUS_OF_SARDIA])
        .unknown_library(P0, 2)
        .build();
    let colossus = s.find_on_battlefield(P0, &COLOSSUS_OF_SARDIA).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(colossus).unwrap().tapped);
}

#[test]
fn composite_golem_sacrifices_for_one_of_each_color() {
    let s = Scenario::new().battlefield(P0, &[COMPOSITE_GOLEM]).build();
    let golem = s.find_on_battlefield(P0, &COMPOSITE_GOLEM).unwrap();
    let s = activate(&s, P0, golem, 0, vec![], Payment::from_pool()).unwrap();
    assert!(s.object(golem).is_none());
    for m in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ] {
        assert_eq!(s.player(P0).mana_pool.get(m), 1, "{m:?}");
    }
}

#[test]
fn conservator_prevents_the_next_two_damage_to_you() {
    let s = Scenario::new()
        .battlefield(P0, &[CONSERVATOR, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let conservator = s.find_on_battlefield(P0, &CONSERVATOR).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let i = ability_index(&s, conservator, "Prevent the next 2");
    let s = resolve_top(&activate(&s, P0, conservator, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(conservator).unwrap().tapped);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn copper_tablet_deals_one_damage_to_each_player_in_their_upkeep() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P1, &[COPPER_TABLET])
        .unknown_library(P0, 2)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).life, 20);
}

fn crown_of_empires_position(regalia: bool) -> GameState {
    let mut sc = Scenario::new()
        .battlefield(P0, &[CROWN_OF_EMPIRES])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3);
    if regalia {
        for name in ["Scepter of Empires", "Throne of Empires"] {
            let id = OracleId::new(format!("test-{name}"));
            sc = sc.permanent(P0, CardDefinition::artifact(id, name, "{0}"));
        }
    }
    let s = sc.build();
    let crown = s.find_on_battlefield(P0, &CROWN_OF_EMPIRES).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, crown, "Tap target creature");
    resolve_top(
        &activate(
            &s,
            P0,
            crown,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

#[test]
fn crown_of_empires_taps_a_creature() {
    let s = crown_of_empires_position(false);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.object(bear).unwrap().tapped);
}

#[test]
fn crown_of_empires_steals_it_with_the_scepter_and_throne() {
    let s = crown_of_empires_position(true);
    let bear = s
        .find_on_battlefield(P0, &BEAR_CUB)
        .expect("P0 controls it");
    assert!(!s.object(bear).unwrap().tapped, "instead of tapping");
}

#[test]
fn crown_of_the_ages_moves_an_aura_to_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CROWN_OF_THE_AGES, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, GLADECOVER_SCOUT])
        .attached(P1, &PACIFISM, P0, &SAVANNAH_LIONS)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let crown = s.find_on_battlefield(P0, &CROWN_OF_THE_AGES).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let scout = s.find_on_battlefield(P1, &GLADECOVER_SCOUT).unwrap();
    let pacifism = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let i = ability_index(&s, crown, "Attach target Aura");
    let s = activate(
        &s,
        P0,
        crown,
        i,
        vec![Target::Object(pacifism)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    // "Another creature" is chosen as it resolves: not the Lions, and not
    // targeted, so the hexproof Scout can be chosen.
    let try_choose = |id| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![id],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(try_choose(lions).is_err(), "another creature");
    assert!(try_choose(bear).is_ok());
    let s = choose(&s, P0, vec![scout]);
    assert_eq!(s.object(pacifism).unwrap().attached_to, Some(scout));
}

#[test]
fn crucible_of_worlds_plays_lands_from_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[CRUCIBLE_OF_WORLDS])
        .graveyard(P0, &[PLAINS])
        .graveyard(P1, &[FOREST])
        .build();
    let play = |card| GameAction::play_land(P0, card).build();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    assert!(apply(&s, play(forest), &ApplyFlags::NONE).is_err());
    let plains = s.find_in_graveyard(P0, &PLAINS).unwrap();
    let s = act(&s, play(plains));
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some());
}

#[test]
fn crumbling_colossus_is_sacrificed_at_end_of_combat_after_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[CRUMBLING_COLOSSUS])
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let colossus = s.find_on_battlefield(P0, &CRUMBLING_COLOSSUS).unwrap();
    assert!(s.has_keyword(colossus, Keyword::Trample));
    let s = attack(&to_declare_attackers(&s), P0, &[colossus], P1);
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    assert_eq!(s.player(P1).life, 13);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &CRUMBLING_COLOSSUS).is_none());
    assert!(s.find_in_graveyard(P0, &CRUMBLING_COLOSSUS).is_some());
}

#[test]
fn crystal_ball_scries_two() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYSTAL_BALL])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ball = s.find_on_battlefield(P0, &CRYSTAL_BALL).unwrap();
    let i = ability_index(&s, ball, "Scry 2");
    let s = resolve_top(&activate(&s, P0, ball, i, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Scry { looked },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a scry, got {:?}", s.pending);
    };
    assert_eq!(looked.len(), 2);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    let library = &s.player(P0).library;
    assert_eq!(s.object(library[0]).unwrap().card.name, "Forest");
    assert_eq!(s.object(library[2]).unwrap().card.name, "Island");
}

#[test]
fn crystal_rod_may_pay_one_for_a_life_when_a_blue_spell_is_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYSTAL_ROD])
        .hand(P1, &[OPT])
        .library(P1, &[ISLAND, ISLAND])
        .mana(P1, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(paid.player(P0).life, 21);
    assert_eq!(paid.player(P0).mana_pool.total(), 0);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).life, 20);
}

#[test]
fn dancing_scimitar_is_a_one_five_flyer() {
    let s = Scenario::new().battlefield(P0, &[DANCING_SCIMITAR]).build();
    let scimitar = s.find_on_battlefield(P0, &DANCING_SCIMITAR).unwrap();
    assert_eq!(
        (s.power(scimitar), s.toughness(scimitar)),
        (Some(1), Some(5))
    );
    assert!(s.has_keyword(scimitar, Keyword::Flying));
}

#[test]
fn darksteel_forge_makes_your_artifacts_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[DARKSTEEL_FORGE, CRYSTAL_BALL, BEAR_CUB])
        .battlefield(P1, &[CRYSTAL_BALL])
        .build();
    let forge = s.find_on_battlefield(P0, &DARKSTEEL_FORGE).unwrap();
    let ball = s.find_on_battlefield(P0, &CRYSTAL_BALL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &CRYSTAL_BALL).unwrap();
    assert!(s.has_keyword(forge, Keyword::Indestructible));
    assert!(s.has_keyword(ball, Keyword::Indestructible));
    assert!(!s.has_keyword(bear, Keyword::Indestructible));
    assert!(!s.has_keyword(theirs, Keyword::Indestructible));
}

#[test]
fn darksteel_ingot_is_indestructible_and_taps_for_any_color() {
    let s = Scenario::new().battlefield(P0, &[DARKSTEEL_INGOT]).build();
    let ingot = s.find_on_battlefield(P0, &DARKSTEEL_INGOT).unwrap();
    assert!(s.has_keyword(ingot, Keyword::Indestructible));
    let i = s
        .abilities_of(ingot)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, ingot, i, Payment::from_pool(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

#[test]
fn defense_grid_taxes_spells_cast_outside_their_controllers_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[DEFENSE_GRID])
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    // On its controller's turn a spell costs what it costs.
    let on_their_turn = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(on_their_turn.stack.len(), 1);
    // P0 casting on P1's turn pays {3} more.
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = Scenario::new().mana(P0, ManaType::Colorless, 3).add_to(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn demons_horn_may_gain_life_when_a_black_spell_is_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[DEMONS_HORN])
        .hand(P0, &[UNBURY])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = cast_mode(
        &s,
        P0,
        &UNBURY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(0),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let taken = option(&s, P0, 1);
    assert_eq!(taken.player(P0).life, 21);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).life, 20);
}

#[test]
fn desecrated_tomb_makes_one_bat_when_creature_cards_leave_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[DESECRATED_TOMB])
        .hand(P0, &[UNBURY])
        .graveyard(P0, &[BEAR_CUB, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Bear Cub")
        .collect();
    let s = cast_mode(
        &s,
        P0,
        &UNBURY,
        bears.iter().map(|b| Target::Object(*b)).collect(),
        Payment::from_pool(),
        Some(1),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    // One trigger for both cards.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let bats = tokens_named(&s, P0, "Bat Token");
    assert_eq!(bats.len(), 1);
    assert!(s.has_keyword(bats[0], Keyword::Flying));
}

#[test]
fn diabolic_machine_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[DIABOLIC_MACHINE])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let machine = s.find_on_battlefield(P0, &DIABOLIC_MACHINE).unwrap();
    assert_eq!((s.power(machine), s.toughness(machine)), (Some(4), Some(4)));
    let i = ability_index(&s, machine, "Regenerate");
    let s = resolve_top(&activate(&s, P0, machine, i, vec![], Payment::from_pool()).unwrap());
    let s = Scenario::new().mana(P0, ManaType::Red, 2).add_to(&s);
    let bolt = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(machine)],
            Payment::from_pool(),
        ))
    };
    let s = bolt(&bolt(&s));
    // Six damage is lethal: regenerated instead.
    assert!(s.object(machine).unwrap().tapped);
    assert_eq!(s.object(machine).unwrap().damage, 0);
}

#[test]
fn diamond_knight_grows_when_you_cast_a_spell_of_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[DIAMOND_KNIGHT, LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast_artifact(&s, &DIAMOND_KNIGHT);
    let knight = enter_choice_for(&s, &DIAMOND_KNIGHT);
    // Color::ALL: white, blue, black, red, green.
    let s = option(&s, P0, 3);
    assert!(s.has_keyword(knight, Keyword::Vigilance));
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .add_to(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger is above the red spell");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((s.power(knight), s.toughness(knight)), (Some(2), Some(2)));
    // A green spell doesn't trigger it.
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn dingus_egg_damages_the_controller_of_a_land_put_into_a_graveyard() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DINGUS_EGG])
        .battlefield(P1, &[EVOLVING_WILDS])
        .unknown_library(P1, 3)
        .build();
    let wilds = s.find_on_battlefield(P1, &EVOLVING_WILDS).unwrap();
    let i = ability_index(&s, wilds, "Search");
    let s = activate(&s, P1, wilds, i, vec![], Payment::from_pool()).unwrap();
    // The trigger is above the Wilds' ability.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn disrupting_scepter_makes_a_player_discard_during_your_turn_only() {
    let sc = || {
        Scenario::new()
            .battlefield(P0, &[DISRUPTING_SCEPTER])
            .unknown_hand(P1, 1)
            .mana(P0, ManaType::Colorless, 3)
    };
    let s = sc().build();
    let scepter = s.find_on_battlefield(P0, &DISRUPTING_SCEPTER).unwrap();
    let i = ability_index(&s, scepter, "discards a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            scepter,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(hand_size(&s, P1), 0);
    assert_eq!(s.player(P1).graveyard.len(), 1);
    // On the opponent's turn it can't be activated.
    let s = sc().active_player(P1).build();
    let scepter = s.find_on_battlefield(P0, &DISRUPTING_SCEPTER).unwrap();
    let s = act(&s, GameAction::pass(P1));
    assert!(
        activate(
            &s,
            P0,
            scepter,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn distorting_lens_changes_a_permanents_color() {
    let s = Scenario::new()
        .battlefield(P0, &[DISTORTING_LENS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let lens = s.find_on_battlefield(P0, &DISTORTING_LENS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, lens, "becomes the color");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lens,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    // Color::ALL: white, blue, black, red, green.
    let s = option(&s, P0, 1);
    assert_eq!(s.characteristics(bear).unwrap().colors, vec![Color::Blue]);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.characteristics(bear).unwrap().colors, vec![Color::Blue]);
    let s = Scenario::new().unknown_library(P1, 2).add_to(&s);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert_eq!(s.characteristics(bear).unwrap().colors, vec![Color::Green]);
}

#[test]
fn diviners_lockbox_draws_three_on_a_correct_name() {
    let s = Scenario::new()
        .battlefield(P0, &[DIVINERS_LOCKBOX])
        .library(P0, &[BEAR_CUB, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let lockbox = s.find_on_battlefield(P0, &DIVINERS_LOCKBOX).unwrap();
    let i = ability_index(&s, lockbox, "Choose a card name");
    let s = resolve_top(&activate(&s, P0, lockbox, i, vec![], Payment::from_pool()).unwrap());
    let right = name(&s, P0, "Bear Cub");
    assert!(right.object(lockbox).is_none(), "sacrificed");
    assert_eq!(hand_size(&right, P0), 3);
    let wrong = name(&s, P0, "Forest");
    assert!(wrong.object(lockbox).is_some());
    assert_eq!(hand_size(&wrong, P0), 0);
}

#[test]
fn door_of_destinies_counts_spells_of_the_chosen_type() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[DOOR_OF_DESTINIES, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_artifact(&s, &DOOR_OF_DESTINIES);
    let s = name(&s, P0, "Bear");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(bear), Some(2));
    let s = Scenario::new().mana(P0, ManaType::Green, 2).add_to(&s);
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(2), Some(1)));
    let s = resolve_top(&s);
    for b in s.find_all_on_battlefield(P0, &BEAR_CUB) {
        assert_eq!(s.power(b), Some(3));
    }
}

#[test]
fn door_to_nothingness_enters_tapped_and_makes_a_player_lose() {
    let s = Scenario::new()
        .hand(P0, &[DOOR_TO_NOTHINGNESS])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = cast_artifact(&s, &DOOR_TO_NOTHINGNESS);
    let door = s.find_on_battlefield(P0, &DOOR_TO_NOTHINGNESS).unwrap();
    assert!(s.object(door).unwrap().tapped);

    let mut sc = Scenario::new().battlefield(P0, &[DOOR_TO_NOTHINGNESS]);
    for t in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ] {
        sc = sc.mana(P0, t, 2);
    }
    let s = sc.build();
    let door = s.find_on_battlefield(P0, &DOOR_TO_NOTHINGNESS).unwrap();
    let i = ability_index(&s, door, "loses the game");
    let s = activate(
        &s,
        P0,
        door,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.object(door).is_none(), "sacrificed");
    let s = resolve_top(&s);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

#[test]
fn dragon_engine_pumps_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGON_ENGINE])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let engine = s.find_on_battlefield(P0, &DRAGON_ENGINE).unwrap();
    let i = ability_index(&s, engine, "+1/+0");
    let s = resolve_top(&activate(&s, P0, engine, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, engine, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(engine), s.toughness(engine)), (Some(3), Some(3)));
}

#[test]
fn dragon_mask_pumps_and_returns_the_creature_at_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGON_MASK, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let mask = s.find_on_battlefield(P0, &DRAGON_MASK).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, mask, "+2/+2");
    // Only a creature you control.
    assert!(
        activate(
            &s,
            P0,
            mask,
            i,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mask,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

#[test]
fn dragons_claw_may_gain_life_when_a_red_spell_is_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONS_CLAW])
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
    assert_eq!(option(&s, P0, 1).player(P0).life, 21);
    assert_eq!(option(&s, P0, 0).player(P0).life, 20);
}

#[test]
fn dragons_hoard_stores_gold_for_dragons_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONS_HOARD])
        .hand(P0, &[SHIVAN_DRAGON])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Red, 6)
        .build();
    let hoard = s.find_on_battlefield(P0, &DRAGONS_HOARD).unwrap();
    let i = ability_index(&s, hoard, "Draw a card");
    // No gold counter yet: can't draw.
    assert!(activate(&s, P0, hoard, i, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(&s, P0, &SHIVAN_DRAGON, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = resolve_top(&s);
    assert_eq!(
        s.object(hoard)
            .unwrap()
            .counter(&CounterKind::Named("gold".into())),
        1
    );
    let s = resolve_top(&activate(&s, P0, hoard, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(hand_size(&s, P0), 1);
    assert!(s.object(hoard).unwrap().tapped);
}

#[test]
fn dragons_hoard_taps_for_any_color() {
    let s = Scenario::new().battlefield(P0, &[DRAGONS_HOARD]).build();
    let hoard = s.find_on_battlefield(P0, &DRAGONS_HOARD).unwrap();
    let i = s
        .characteristics(hoard)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, hoard, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

#[test]
fn druidic_satchel_branches_on_the_revealed_card() {
    let run = |top: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[DRUIDIC_SATCHEL])
            .library(P0, &[top, LIGHTNING_BOLT])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let satchel = s.find_on_battlefield(P0, &DRUIDIC_SATCHEL).unwrap();
        let i = ability_index(&s, satchel, "Reveal the top card");
        resolve_top(&activate(&s, P0, satchel, i, vec![], Payment::from_pool()).unwrap())
    };
    let s = run(BEAR_CUB);
    assert_eq!(tokens_named(&s, P0, "Saproling Token").len(), 1);
    assert_eq!(s.player(P0).life, 20);
    let s = run(FOREST);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(tokens_named(&s, P0, "Saproling Token").is_empty());
    // The next card (a Bolt) isn't looked at again.
    assert_eq!(s.player(P0).life, 20);
    let s = run(LIGHTNING_BOLT);
    assert_eq!(s.player(P0).life, 22);
    assert!(tokens_named(&s, P0, "Saproling Token").is_empty());
}

#[test]
fn elixir_of_immortality_gains_five_and_shuffles_itself_and_the_graveyard_away() {
    let s = Scenario::new()
        .battlefield(P0, &[ELIXIR_OF_IMMORTALITY])
        .graveyard(P0, &[BEAR_CUB, FOREST])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let elixir = s.find_on_battlefield(P0, &ELIXIR_OF_IMMORTALITY).unwrap();
    let i = ability_index(&s, elixir, "gain 5 life");
    let s = resolve_top(&activate(&s, P0, elixir, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 25);
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert_eq!(s.player(P0).library.len(), 4);
    assert!(find_in_library(&s, P0, &ELIXIR_OF_IMMORTALITY).is_some());
}

#[test]
fn ensnaring_bridge_stops_creatures_with_power_above_your_hand_size() {
    let sc = |hand: &[OracleId]| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ENSNARING_BRIDGE, BEAR_CUB])
            .hand(P0, hand)
    };
    let s = sc(&[FOREST]).build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(try_attack(&s, bear).is_err());
    let s = sc(&[FOREST, FOREST]).build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(try_attack(&s, bear).is_ok());
}

#[test]
fn epitaph_golem_puts_a_graveyard_card_on_the_bottom() {
    let s = Scenario::new()
        .battlefield(P0, &[EPITAPH_GOLEM])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[FOREST])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let golem = s.find_on_battlefield(P0, &EPITAPH_GOLEM).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let i = ability_index(&s, golem, "bottom of your library");
    assert!(
        activate(
            &s,
            P0,
            golem,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "only your graveyard"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            golem,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Bear Cub");
}

#[test]
fn explosive_apparatus_deals_two_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[EXPLOSIVE_APPARATUS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let apparatus = s.find_on_battlefield(P0, &EXPLOSIVE_APPARATUS).unwrap();
    let i = ability_index(&s, apparatus, "2 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            apparatus,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &EXPLOSIVE_APPARATUS).is_some());
}

#[test]
fn fellwar_stone_adds_a_color_an_opponents_land_could_produce() {
    let s = Scenario::new()
        .battlefield(P0, &[FELLWAR_STONE, ISLAND])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let stone = s.find_on_battlefield(P0, &FELLWAR_STONE).unwrap();
    let red = activate_for_mana(&s, P0, stone, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(red.player(P0).mana_pool.get(ManaType::Red), 1);
    // Your own Island doesn't count.
    assert!(activate_for_mana(&s, P0, stone, 0, Payment::default(), ManaType::Blue).is_err());
}

#[test]
fn ferozs_ban_makes_creature_spells_cost_two_more() {
    let sc = |n: u32| {
        Scenario::new()
            .battlefield(P1, &[FEROZS_BAN])
            .hand(P0, &[BEAR_CUB, LIGHTNING_BOLT])
            .mana(P0, ManaType::Green, n)
            .mana(P0, ManaType::Red, 1)
    };
    let s = sc(2).build();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
    // A noncreature spell costs the same.
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let s = sc(3).build();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn field_creeper_is_a_two_one_artifact_creature() {
    let s = Scenario::new().battlefield(P0, &[FIELD_CREEPER]).build();
    let creeper = s.find_on_battlefield(P0, &FIELD_CREEPER).unwrap();
    assert_eq!((s.power(creeper), s.toughness(creeper)), (Some(2), Some(1)));
    assert!(
        s.characteristics(creeper)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
}

#[test]
fn fire_diamond_enters_tapped_and_taps_for_red() {
    let s = Scenario::new()
        .hand(P0, &[FIRE_DIAMOND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_artifact(&s, &FIRE_DIAMOND);
    let diamond = s.find_on_battlefield(P0, &FIRE_DIAMOND).unwrap();
    assert!(s.object(diamond).unwrap().tapped);
    let s = Scenario::new().battlefield(P0, &[FIRE_DIAMOND]).build();
    let diamond = s.find_on_battlefield(P0, &FIRE_DIAMOND).unwrap();
    let s = activate(&s, P0, diamond, 1, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

#[test]
fn flying_carpet_grants_flying_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[FLYING_CARPET, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let carpet = s.find_on_battlefield(P0, &FLYING_CARPET).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, carpet, "gains flying");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            carpet,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(s.object(carpet).unwrap().tapped);
}

#[test]
fn fodder_cannon_sacrifices_a_creature_to_deal_four_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[FODDER_CANNON, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let cannon = s.find_on_battlefield(P0, &FODDER_CANNON).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, cannon, "4 damage");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(lions)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, cannon, i, vec![Target::Object(angel)], pay).unwrap());
    assert!(s.object(lions).is_none());
    assert!(s.object(angel).is_none(), "4 damage kills a 4/4");
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn forgotten_sentinel_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[FORGOTTEN_SENTINEL])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_artifact(&s, &FORGOTTEN_SENTINEL);
    let sentinel = s.find_on_battlefield(P0, &FORGOTTEN_SENTINEL).unwrap();
    assert!(s.object(sentinel).unwrap().tapped);
    assert_eq!(
        (s.power(sentinel), s.toughness(sentinel)),
        (Some(4), Some(3))
    );
}

/// Passes from P1's end step until P0's upkeep has a trigger, then resolves it.
fn resolve_in_p0_upkeep(s: &GameState) -> GameState {
    let s = advance_until(s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    resolve_top(&s)
}

#[test]
fn fountain_of_renewal_gains_life_in_your_upkeep_and_sacrifices_to_draw() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[FOUNTAIN_OF_RENEWAL])
        .unknown_library(P0, 3)
        .build();
    let s = resolve_in_p0_upkeep(&s);
    assert_eq!(s.player(P0).life, 21);

    let s = Scenario::new()
        .battlefield(P0, &[FOUNTAIN_OF_RENEWAL])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let fountain = s.find_on_battlefield(P0, &FOUNTAIN_OF_RENEWAL).unwrap();
    let i = ability_index(&s, fountain, "Draw a card");
    let s = resolve_top(&activate(&s, P0, fountain, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(fountain).is_none());
    assert_eq!(hand_size(&s, P0), 1);
}

#[test]
fn fountain_of_youth_gains_one_life() {
    let s = Scenario::new()
        .battlefield(P0, &[FOUNTAIN_OF_YOUTH])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let fountain = s.find_on_battlefield(P0, &FOUNTAIN_OF_YOUTH).unwrap();
    let i = ability_index(&s, fountain, "gain 1 life");
    let s = resolve_top(&activate(&s, P0, fountain, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 21);
    assert!(s.object(fountain).unwrap().tapped);
}

#[test]
fn gargoyle_sentinel_loses_defender_and_gains_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[GARGOYLE_SENTINEL])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let gargoyle = s.find_on_battlefield(P0, &GARGOYLE_SENTINEL).unwrap();
    assert!(s.has_keyword(gargoyle, Keyword::Defender));
    let i = ability_index(&s, gargoyle, "loses defender");
    let s = resolve_top(&activate(&s, P0, gargoyle, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.has_keyword(gargoyle, Keyword::Defender));
    assert!(s.has_keyword(gargoyle, Keyword::Flying));
}

#[test]
fn gauntlet_of_might_pumps_red_creatures_and_doubles_mountains() {
    let s = Scenario::new()
        .battlefield(P0, &[GAUNTLET_OF_MIGHT, MOUNTAIN, BEAR_CUB])
        .battlefield(P1, &[CANYON_MINOTAUR])
        .build();
    let minotaur = s.find_on_battlefield(P1, &CANYON_MINOTAUR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(
        (s.power(minotaur), s.toughness(minotaur)),
        (Some(4), Some(4))
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(2)));
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = activate(&s, P0, mountain, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
}

#[test]
fn gauntlets_of_chaos_exchanges_permanents_sharing_a_type_and_destroys_their_auras() {
    let s = Scenario::new()
        .battlefield(P0, &[GAUNTLETS_OF_CHAOS, SAVANNAH_LIONS])
        .battlefield(P1, &[FOREST, BEAR_CUB])
        .attached(P0, &PACIFISM, P1, &BEAR_CUB)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let gauntlets = s.find_on_battlefield(P0, &GAUNTLETS_OF_CHAOS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let i = ability_index(&s, gauntlets, "Exchange control");
    let go = |b| {
        activate(
            &s,
            P0,
            gauntlets,
            i,
            vec![Target::Object(lions), Target::Object(b)],
            Payment::from_pool(),
        )
    };
    assert!(go(forest).is_err(), "a land shares no type with a creature");
    let s = resolve_top(&go(bear).unwrap());
    assert_eq!(s.object(bear).unwrap().controller, P0);
    assert_eq!(s.object(lions).unwrap().controller, P1);
    assert!(s.find_on_battlefield(P0, &PACIFISM).is_none(), "destroyed");
}

#[test]
fn gearsmith_guardian_gets_two_power_with_a_blue_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GEARSMITH_GUARDIAN])
        .build();
    let guardian = s.find_on_battlefield(P0, &GEARSMITH_GUARDIAN).unwrap();
    assert_eq!(s.power(guardian), Some(3));
    let s = Scenario::new().battlefield(P1, &[AEGIS_TURTLE]).add_to(&s);
    assert_eq!(s.power(guardian), Some(3), "the opponent's blue creature");
    let s = Scenario::new().battlefield(P0, &[AEGIS_TURTLE]).add_to(&s);
    assert_eq!(
        (s.power(guardian), s.toughness(guardian)),
        (Some(5), Some(5))
    );
}

#[test]
fn gem_of_becoming_finds_an_island_a_swamp_and_a_mountain() {
    let s = Scenario::new()
        .battlefield(P0, &[GEM_OF_BECOMING])
        .library(P0, &[ISLAND, SWAMP, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let gem = s.find_on_battlefield(P0, &GEM_OF_BECOMING).unwrap();
    let picks: Vec<ObjectId> = [ISLAND, SWAMP, MOUNTAIN]
        .iter()
        .map(|c| find_in_library(&s, P0, c).unwrap())
        .collect();
    let s = resolve_top(&activate(&s, P0, gem, 0, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, picks);
    assert!(s.object(gem).is_none());
    assert_eq!(hand_size(&s, P0), 3);
    for c in [ISLAND, SWAMP, MOUNTAIN] {
        assert!(s.find_in_hand(P0, &c).is_some());
    }
    assert!(find_in_library(&s, P0, &FOREST).is_some());
}

#[test]
fn gold_forged_sentinel_is_a_four_four_flyer() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLD_FORGED_SENTINEL])
        .build();
    let sentinel = s.find_on_battlefield(P0, &GOLD_FORGED_SENTINEL).unwrap();
    assert!(s.has_keyword(sentinel, Keyword::Flying));
    assert_eq!(
        (s.power(sentinel), s.toughness(sentinel)),
        (Some(4), Some(4))
    );
}

#[test]
fn golos_fetches_a_land_tapped_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[GOLOS_TIRELESS_PILGRIM])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = cast_artifact(&s, &GOLOS_TIRELESS_PILGRIM);
    let s = option(&resolve_top(&s), P0, 1);
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
}

#[test]
fn golos_exiles_three_that_may_be_played_free_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLOS_TIRELESS_PILGRIM])
        .library(P0, &[BEAR_CUB, FOREST, SHOCK, ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let golos = s.find_on_battlefield(P0, &GOLOS_TIRELESS_PILGRIM).unwrap();
    let i = ability_index(&s, golos, "Exile the top three");
    let s = resolve_top(&activate(&s, P0, golos, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.exile.len(), 3);
    let bear = exiled(&s, &BEAR_CUB);
    let s = cast_from(
        &s,
        P0,
        bear,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

#[test]
fn gorgon_flail_gives_plus_one_and_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &GORGON_FLAIL, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
}

#[test]
fn grafted_skullcap_draws_an_extra_card_and_discards_your_hand_at_end_step() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[GRAFTED_SKULLCAP])
        .unknown_library(P0, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(hand_size(&s, P0), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(hand_size(&s, P0), 0);
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

#[test]
fn grapeshot_catapult_pings_only_a_flyer() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAPESHOT_CATAPULT])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let catapult = s.find_on_battlefield(P0, &GRAPESHOT_CATAPULT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, catapult, "1 damage");
    let at = |t| {
        activate(
            &s,
            P0,
            catapult,
            i,
            vec![Target::Object(t)],
            Payment::default(),
        )
    };
    assert!(at(bear).is_err(), "no flying");
    let s = resolve_top(&at(angel).unwrap());
    assert_eq!(s.object(angel).unwrap().damage, 1);
}

#[test]
fn greatsword_gives_plus_three_power() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &GREATSWORD, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(2)));
}

#[test]
fn grindclock_stores_charge_and_mills_that_many() {
    let charge = CounterKind::Named("charge".into());
    let s = Scenario::new().battlefield(P0, &[GRINDCLOCK]).build();
    let clock = s.find_on_battlefield(P0, &GRINDCLOCK).unwrap();
    let i = ability_index(&s, clock, "Put a charge counter");
    let s = resolve_top(&activate(&s, P0, clock, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.object(clock).unwrap().counter(&charge), 1);

    let s = Scenario::new()
        .battlefield(P0, &[GRINDCLOCK])
        .counters(P0, &GRINDCLOCK, charge, 2)
        .unknown_library(P1, 5)
        .build();
    let clock = s.find_on_battlefield(P0, &GRINDCLOCK).unwrap();
    let i = ability_index(&s, clock, "mills X");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            clock,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P1).library.len(), 3);
}

fn grinning_totem_exiles(card: &OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[GRINNING_TOTEM])
        .library(P1, &[BEAR_CUB, FOREST, FOREST, FOREST])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let totem = s.find_on_battlefield(P0, &GRINNING_TOTEM).unwrap();
    let pick = find_in_library(&s, P1, card).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            totem,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = choose(&s, P0, vec![pick]);
    assert!(s.object(totem).is_none());
    assert_eq!(s.player(P1).library.len(), 3);
    s
}

#[test]
fn grinning_totem_puts_an_unplayed_card_into_its_owners_graveyard_at_your_upkeep() {
    let s = grinning_totem_exiles(&BEAR_CUB);
    exiled(&s, &BEAR_CUB);
    let s = resolve_in_p0_upkeep(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.exile.is_empty());
}

#[test]
fn grinning_totem_lets_you_play_the_card() {
    let s = grinning_totem_exiles(&BEAR_CUB);
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .add_to(&s);
    let bear = exiled(&s, &BEAR_CUB);
    let s = resolve_top(&cast_from(&s, P0, bear, vec![], Payment::from_pool()).unwrap());
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Its upkeep trigger finds nothing to move.
    let s = resolve_in_p0_upkeep(&s);
    assert!(s.object(bear).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
}

#[test]
fn guardian_automaton_gains_three_life_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GUARDIAN_AUTOMATON])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let automaton = s.find_on_battlefield(P0, &GUARDIAN_AUTOMATON).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(automaton)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn guardian_of_the_ages_loses_defender_and_gains_trample_when_attacked() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GUARDIAN_OF_THE_AGES])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let guardian = s.find_on_battlefield(P0, &GUARDIAN_OF_THE_AGES).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(guardian, Keyword::Defender));
    let s = attack(&s, P1, &[bear], P0);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(!s.has_keyword(guardian, Keyword::Defender));
    assert!(s.has_keyword(guardian, Keyword::Trample));
    // It lasts past the turn.
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    assert!(s.has_keyword(guardian, Keyword::Trample));
}

#[test]
fn guardians_of_meletis_is_a_zero_six_defender() {
    let s = Scenario::new()
        .battlefield(P0, &[GUARDIANS_OF_MELETIS])
        .build();
    let guardians = s.find_on_battlefield(P0, &GUARDIANS_OF_MELETIS).unwrap();
    assert!(s.has_keyword(guardians, Keyword::Defender));
    assert_eq!(
        (s.power(guardians), s.toughness(guardians)),
        (Some(0), Some(6))
    );
}

/// Haunted Plate Mail: with no creatures, it becomes a 4/4 Spirit artifact
/// creature that's no longer an Equipment (205.1a); with a creature, it
/// can't.
#[test]
fn haunted_plate_mail_becomes_a_spirit() {
    let s = Scenario::new()
        .battlefield(P0, &[HAUNTED_PLATE_MAIL])
        .build();
    let mail = s.find_on_battlefield(P0, &HAUNTED_PLATE_MAIL).unwrap();
    let index = ability_index(&s, mail, "becomes a 4/4 Spirit");
    let awake = resolve_top(&activate(&s, P0, mail, index, vec![], Payment::default()).unwrap());
    let chars = awake.characteristics(mail).unwrap();
    assert!(chars.is_creature() && chars.has_type(CardType::Artifact));
    assert!(chars.has_subtype("Spirit") && !chars.has_subtype("Equipment"));
    assert_eq!(
        (awake.power(mail), awake.toughness(mail)),
        (Some(4), Some(4))
    );
    let with_bear = Scenario::new().battlefield(P0, &[BEAR_CUB]).add_to(&s);
    assert!(activate(&with_bear, P0, mail, index, vec![], Payment::default()).is_err());
}

#[test]
fn hangarback_walker_enters_with_x_counters_and_leaves_that_many_thopters() {
    let s = Scenario::new()
        .hand(P0, &[HANGARBACK_WALKER, SHOCK])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &HANGARBACK_WALKER,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let walker = s.find_on_battlefield(P0, &HANGARBACK_WALKER).unwrap();
    assert_eq!((s.power(walker), s.toughness(walker)), (Some(2), Some(2)));
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(walker)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let thopters = tokens_named(&s, P0, "Thopter Token");
    assert_eq!(thopters.len(), 2);
    assert!(s.has_keyword(thopters[0], Keyword::Flying));
}

#[test]
fn hangarback_walker_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[HANGARBACK_WALKER])
        .counters(P0, &HANGARBACK_WALKER, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let walker = s.find_on_battlefield(P0, &HANGARBACK_WALKER).unwrap();
    let i = ability_index(&s, walker, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, walker, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(walker), s.toughness(walker)), (Some(2), Some(2)));
}

#[test]
fn heart_piercer_bow_pings_a_defending_creature_when_equipped_creature_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &HEART_PIERCER_BOW, P0, &BEAR_CUB)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(lions)])
    } else {
        s
    };
    assert_eq!(s.stack[0].targets, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    assert!(s.object(lions).is_none(), "1 damage kills a 2/1");
}

#[test]
fn helm_of_the_gods_counts_your_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, PHYREXIAN_ARENA, PHYREXIAN_ARENA])
        .battlefield(P1, &[PHYREXIAN_ARENA])
        .attached(P0, &HELM_OF_THE_GODS, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
}

#[test]
fn hot_soup_makes_it_unblockable() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &HOT_SOUP, P0, &BEAR_CUB)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[bear], P1);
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
                    attacker: bear,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

#[test]
fn hot_soup_destroys_the_creature_when_it_is_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .attached(P0, &HOT_SOUP, P0, &SERRA_ANGEL)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.object(angel).is_none());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

#[test]
fn howling_mine_draws_an_extra_card_while_untapped() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[HOWLING_MINE])
        .unknown_library(P0, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(hand_size(&s, P0), 2);

    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield_tapped(P0, &[HOWLING_MINE])
        .unknown_library(P0, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert!(s.stack.is_empty(), "tapped: no trigger");
    assert_eq!(hand_size(&s, P0), 1);
}

#[test]
fn icon_of_ancestry_pumps_the_chosen_type_and_finds_one() {
    let s = Scenario::new()
        .hand(P0, &[ICON_OF_ANCESTRY])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST, BEAR_CUB, SAVANNAH_LIONS, ISLAND])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast_artifact(&s, &ICON_OF_ANCESTRY);
    let s = name(&s, P0, "Bear");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert_eq!(s.power(lions), Some(2));
    assert_eq!(s.power(theirs), Some(2));

    let s = Scenario::new().mana(P0, ManaType::Colorless, 3).add_to(&s);
    let icon = s.find_on_battlefield(P0, &ICON_OF_ANCESTRY).unwrap();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, icon, "Look at the top three");
    let s = resolve_top(&activate(&s, P0, icon, i, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
    let top = s.object(s.player(P0).library[0]).unwrap();
    assert_eq!(top.card.name, "Island", "the rest went to the bottom");
}

#[test]
fn icy_manipulator_taps_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[ICY_MANIPULATOR])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let icy = s.find_on_battlefield(P0, &ICY_MANIPULATOR).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            icy,
            0,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.object(icy).unwrap().tapped);
}

#[test]
fn infinite_hourglass_pumps_all_creatures_per_time_counter() {
    let time = CounterKind::Named("time".into());
    let s = Scenario::new()
        .battlefield(P0, &[INFINITE_HOURGLASS])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P0, &INFINITE_HOURGLASS, time, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
}

#[test]
fn infinite_hourglass_gains_a_counter_and_any_player_removes_one_in_an_upkeep() {
    let time = CounterKind::Named("time".into());
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[INFINITE_HOURGLASS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let glass = s.find_on_battlefield(P0, &INFINITE_HOURGLASS).unwrap();
    let i = ability_index(&s, glass, "Remove a time counter");
    assert!(
        activate(&s, P0, glass, i, vec![], Payment::from_pool()).is_err(),
        "only during an upkeep"
    );
    let s = resolve_in_p0_upkeep(&s);
    assert_eq!(s.object(glass).unwrap().counter(&time), 1);
    // The opponent removes it in the same upkeep.
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(s.priority, Some(P1));
    let s = Scenario::new().mana(P1, ManaType::Colorless, 3).add_to(&s);
    let s = resolve_top(&activate(&s, P1, glass, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.object(glass).unwrap().counter(&time), 0);
    assert_eq!(s.object(glass).unwrap().controller, P0);
}

#[test]
fn iron_star_may_pay_one_for_a_life_when_a_red_spell_is_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[IRON_STAR])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(paid.player(P0).life, 21);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).life, 20);
}

#[test]
fn ivory_cup_may_pay_one_for_a_life_when_a_white_spell_is_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[IVORY_CUP])
        .hand(P1, &[SAVANNAH_LIONS])
        .mana(P1, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(paid.player(P0).life, 21);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).life, 20);
}

#[test]
fn ivory_tower_gains_life_for_cards_in_hand_beyond_four() {
    let tower = |hand: &[OracleId]| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[IVORY_TOWER])
            .hand(P0, hand)
            .build();
        resolve_in_p0_upkeep(&s).player(P0).life
    };
    assert_eq!(tower(&[FOREST; 6]), 22);
    assert_eq!(tower(&[FOREST; 3]), 20, "a negative X gains nothing");
}

#[test]
fn jade_statue_is_a_golem_only_until_end_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[JADE_STATUE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let statue = s.find_on_battlefield(P0, &JADE_STATUE).unwrap();
    assert!(
        activate(&s, P0, statue, 0, vec![], Payment::from_pool()).is_err(),
        "only during combat"
    );
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[JADE_STATUE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let statue = s.find_on_battlefield(P0, &JADE_STATUE).unwrap();
    let s = resolve_top(&activate(&s, P0, statue, 0, vec![], Payment::from_pool()).unwrap());
    let c = s.characteristics(statue).unwrap();
    assert!(c.is_creature() && c.has_type(CardType::Artifact) && c.has_subtype("Golem"));
    assert_eq!((s.power(statue), s.toughness(statue)), (Some(3), Some(6)));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(!s.is_creature(statue));
}

#[test]
fn jalum_tome_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[JALUM_TOME])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let tome = s.find_on_battlefield(P0, &JALUM_TOME).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = resolve_top(&activate(&s, P0, tome, 0, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(hand_size(&s, P0), 1);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

#[test]
fn jandors_saddlebags_untaps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[JANDORS_SADDLEBAGS])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bags = s.find_on_battlefield(P0, &JANDORS_SADDLEBAGS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bags,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!s.object(bear).unwrap().tapped);
}

#[test]
fn jayemdae_tome_draws_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[JAYEMDAE_TOME])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let tome = s.find_on_battlefield(P0, &JAYEMDAE_TOME).unwrap();
    let s = resolve_top(&activate(&s, P0, tome, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(hand_size(&s, P0), 1);
    assert!(s.object(tome).unwrap().tapped);
}

#[test]
fn jesters_cap_exiles_three_cards_from_a_library() {
    let s = Scenario::new()
        .battlefield(P0, &[JESTERS_CAP])
        .library(P1, &[BEAR_CUB, SHOCK, SERRA_ANGEL, FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let cap = s.find_on_battlefield(P0, &JESTERS_CAP).unwrap();
    let picks: Vec<ObjectId> = [BEAR_CUB, SHOCK, SERRA_ANGEL]
        .iter()
        .map(|c| find_in_library(&s, P1, c).unwrap())
        .collect();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cap,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = choose(&s, P0, picks);
    assert!(s.object(cap).is_none());
    assert_eq!(exiled_by(&s, P1), 3);
    assert_eq!(s.player(P1).library.len(), 2);
}

#[test]
fn jinxed_idol_hurts_you_and_can_be_given_away() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[JINXED_IDOL])
        .build();
    let s = resolve_in_p0_upkeep(&s);
    assert_eq!(s.player(P0).life, 18);

    let s = Scenario::new()
        .battlefield(P0, &[JINXED_IDOL, BEAR_CUB])
        .build();
    let idol = s.find_on_battlefield(P0, &JINXED_IDOL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, idol, "gains control");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, idol, i, vec![Target::Player(P1)], pay).unwrap());
    assert!(s.object(bear).is_none());
    assert_eq!(s.object(idol).unwrap().controller, P1);
}

#[test]
fn jovens_tools_lets_only_walls_block() {
    let s = Scenario::new()
        .battlefield(P0, &[JOVENS_TOOLS, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS, LIVING_WALL])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let tools = s.find_on_battlefield(P0, &JOVENS_TOOLS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let wall = s.find_on_battlefield(P1, &LIVING_WALL).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tools,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let try_block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: bear,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_block(lions).is_err());
    assert!(try_block(wall).is_ok());
}

#[test]
fn kite_shield_gives_plus_zero_plus_three() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &KITE_SHIELD, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(5)));
}

#[test]
fn kitesail_gives_plus_one_and_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &KITESAIL, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

#[test]
fn krakens_eye_may_gain_life_when_a_blue_spell_is_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[KRAKENS_EYE])
        .hand(P1, &[OPT])
        .library(P1, &[ISLAND, ISLAND])
        .mana(P1, ManaType::Blue, 1)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(option(&s, P0, 1).player(P0).life, 21);
    assert_eq!(option(&s, P0, 0).player(P0).life, 20);
}

#[test]
fn legacy_weapon_exiles_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[LEGACY_WEAPON])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let weapon = s.find_on_battlefield(P0, &LEGACY_WEAPON).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            weapon,
            0,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    exiled(&s, &SERRA_ANGEL);
}

#[test]
fn legacy_weapon_shuffles_into_its_library_instead_of_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[LEGACY_WEAPON])
        .hand(P1, &[DISENCHANT])
        .mana(P1, ManaType::White, 1)
        .mana(P1, ManaType::Colorless, 1)
        .active_player(P1)
        .build();
    let weapon = s.find_on_battlefield(P0, &LEGACY_WEAPON).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(weapon)],
        Payment::from_pool(),
    ));
    assert!(s.object(weapon).is_none());
    assert!(s.find_in_graveyard(P0, &LEGACY_WEAPON).is_none());
    assert!(find_in_library(&s, P0, &LEGACY_WEAPON).is_some());
}

#[test]
fn leonin_scimitar_gives_plus_one() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &LEONIN_SCIMITAR, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
}

#[test]
fn living_wall_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[LIVING_WALL])
        .hand(P1, &[DOOM_BLADE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let wall = s.find_on_battlefield(P0, &LIVING_WALL).unwrap();
    assert!(s.has_keyword(wall, Keyword::Defender));
    let i = ability_index(&s, wall, "Regenerate");
    let s = resolve_top(&activate(&s, P0, wall, i, vec![], Payment::from_pool()).unwrap());
    let s = act(&s, GameAction::pass(P0));
    let s = Scenario::new()
        .mana(P1, ManaType::Black, 1)
        .mana(P1, ManaType::Colorless, 1)
        .add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P1,
        &DOOM_BLADE,
        vec![Target::Object(wall)],
        Payment::from_pool(),
    ));
    assert!(s.object(wall).unwrap().tapped, "regenerated");
}

#[test]
fn loxodon_warhammer_gives_plus_three_trample_and_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &LOXODON_WARHAMMER, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(2)));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
}

#[test]
fn mage_ring_responder_deals_seven_to_a_defending_creature_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MAGE_RING_RESPONDER])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let responder = s.find_on_battlefield(P0, &MAGE_RING_RESPONDER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[responder], P1);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(angel)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.object(angel).is_none());
}

#[test]
fn mage_ring_responder_stays_tapped_until_you_pay_seven() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield_tapped(P0, &[MAGE_RING_RESPONDER])
        .unknown_library(P0, 2)
        .build();
    let responder = s.find_on_battlefield(P0, &MAGE_RING_RESPONDER).unwrap();
    let s = advance_until(&s, |s| s.turn.active_player == P0 && s.priority.is_some());
    assert!(s.object(responder).unwrap().tapped, "didn't untap");
    let s = Scenario::new().mana(P0, ManaType::Colorless, 7).add_to(&s);
    let i = ability_index(&s, responder, "Untap this");
    let s = resolve_top(&activate(&s, P0, responder, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.object(responder).unwrap().tapped);
}

fn mana_ability_at(s: &GameState, source: ObjectId, nth: usize) -> usize {
    s.abilities_of(source)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .nth(nth)
        .unwrap()
        .0
}

#[test]
fn magebane_armor_pumps_takes_flying_and_prevents_noncombat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[DANCING_SCIMITAR])
        .attached(P0, &MAGEBANE_ARMOR, P0, &DANCING_SCIMITAR)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let scimitar = s.find_on_battlefield(P0, &DANCING_SCIMITAR).unwrap();
    assert_eq!(
        (s.power(scimitar), s.toughness(scimitar)),
        (Some(3), Some(9))
    );
    assert!(!s.has_keyword(scimitar, Keyword::Flying));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(scimitar)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(scimitar).unwrap().damage, 0);
}

#[test]
fn magistrates_scepter_stores_charge_and_takes_an_extra_turn() {
    let charge = CounterKind::Named("charge".into());
    let s = Scenario::new()
        .battlefield(P0, &[MAGISTRATES_SCEPTER])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let scepter = s.find_on_battlefield(P0, &MAGISTRATES_SCEPTER).unwrap();
    let i = ability_index(&s, scepter, "Put a charge counter");
    let s = resolve_top(&activate(&s, P0, scepter, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.object(scepter).unwrap().counter(&charge), 1);
    let i = ability_index(&s, scepter, "extra turn");
    assert!(activate(&s, P0, scepter, i, vec![], Payment::default()).is_err());

    let s = Scenario::new()
        .battlefield(P0, &[MAGISTRATES_SCEPTER])
        .counters(P0, &MAGISTRATES_SCEPTER, charge.clone(), 3)
        .build();
    let scepter = s.find_on_battlefield(P0, &MAGISTRATES_SCEPTER).unwrap();
    let i = ability_index(&s, scepter, "extra turn");
    let s = resolve_top(&activate(&s, P0, scepter, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.object(scepter).unwrap().counter(&charge), 0);
    assert_eq!(s.turn.extra_turns.len(), 1);
}

#[test]
fn mana_prism_adds_colorless_or_filters_into_any_color() {
    let s = Scenario::new().battlefield(P0, &[MANA_PRISM]).build();
    let prism = s.find_on_battlefield(P0, &MANA_PRISM).unwrap();
    let plain = mana_ability_at(&s, prism, 0);
    let tapped = activate(&s, P0, prism, plain, vec![], Payment::from_pool()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Colorless), 1);

    let s = Scenario::new()
        .battlefield(P0, &[MANA_PRISM])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let prism = s.find_on_battlefield(P0, &MANA_PRISM).unwrap();
    let filter = mana_ability_at(&s, prism, 1);
    let s = activate_for_mana(&s, P0, prism, filter, Payment::from_pool(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 0);
}

#[test]
fn mana_vault_adds_three_and_stays_tapped() {
    let s = Scenario::new().battlefield(P0, &[MANA_VAULT]).build();
    let vault = s.find_on_battlefield(P0, &MANA_VAULT).unwrap();
    let i = mana_ability_at(&s, vault, 0);
    let s = activate(&s, P0, vault, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 3);
}

#[test]
fn mana_vault_untaps_for_four_or_hurts_in_the_draw_step() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield_tapped(P0, &[MANA_VAULT, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .unknown_library(P0, 2)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let vault = s.find_on_battlefield(P0, &MANA_VAULT).unwrap();
    assert!(s.object(vault).unwrap().tapped, "doesn't untap");
    let s = resolve_top(&s);
    let mountains = lands(&s, P0, &MOUNTAIN);
    let paid = pay(&s, P0, Some(Payment::tap(&mountains)));
    assert!(!paid.object(vault).unwrap().tapped);
    let paid = advance_until(&paid, |s| s.turn.step == Step::Draw && s.priority.is_some());
    assert!(paid.stack.is_empty(), "untapped: no draw-step trigger");

    let declined = pay(&s, P0, None);
    assert!(declined.object(vault).unwrap().tapped);
    let declined = advance_until(&declined, |s| {
        s.turn.step == Step::Draw && !s.stack.is_empty()
    });
    let declined = resolve_top(&declined);
    assert_eq!(declined.player(P0).life, 19);
}

#[test]
fn manalith_adds_any_color() {
    let s = Scenario::new().battlefield(P0, &[MANALITH]).build();
    let lith = s.find_on_battlefield(P0, &MANALITH).unwrap();
    let s = activate_for_mana(&s, P0, lith, 0, Payment::from_pool(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

#[test]
fn manifold_key_untaps_another_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[MANIFOLD_KEY])
        .battlefield_tapped(P0, &[MANA_VAULT])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let key = s.find_on_battlefield(P0, &MANIFOLD_KEY).unwrap();
    let vault = s.find_on_battlefield(P0, &MANA_VAULT).unwrap();
    let i = ability_index(&s, key, "Untap another");
    assert!(
        activate(
            &s,
            P0,
            key,
            i,
            vec![Target::Object(key)],
            Payment::from_pool()
        )
        .is_err(),
        "another artifact"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            key,
            i,
            vec![Target::Object(vault)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!s.object(vault).unwrap().tapped);
    assert!(s.object(key).unwrap().tapped);
}

#[test]
fn manifold_key_makes_a_creature_unblockable() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[MANIFOLD_KEY, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let key = s.find_on_battlefield(P0, &MANIFOLD_KEY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, key, "can't be blocked");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            key,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = to_declare_attackers(&s);
    let s = try_attack(&s, bear).unwrap();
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
                    attacker: bear,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

#[test]
fn mantis_engine_gains_flying_and_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[MANTIS_ENGINE])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let engine = s.find_on_battlefield(P0, &MANTIS_ENGINE).unwrap();
    assert!(!s.has_keyword(engine, Keyword::Flying));
    let i = ability_index(&s, engine, "gains flying");
    let s = resolve_top(&activate(&s, P0, engine, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(engine, Keyword::Flying));
    assert!(!s.has_keyword(engine, Keyword::FirstStrike));
    let i = ability_index(&s, engine, "gains first strike");
    let s = resolve_top(&activate(&s, P0, engine, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(engine, Keyword::FirstStrike));
}

#[test]
fn marauders_axe_gives_plus_two_power() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &MARAUDERS_AXE, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
}

#[test]
fn marble_and_moss_diamonds_enter_tapped_and_tap_for_their_color() {
    for (card, color) in [
        (MARBLE_DIAMOND, ManaType::White),
        (MOSS_DIAMOND, ManaType::Green),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let s = resolve_top(&cast(&s, P0, &card, vec![], Payment::from_pool()));
        let diamond = s.find_on_battlefield(P0, &card).unwrap();
        assert!(s.object(diamond).unwrap().tapped);
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let diamond = s.find_on_battlefield(P0, &card).unwrap();
        let i = mana_ability_at(&s, diamond, 0);
        let s = activate(&s, P0, diamond, i, vec![], Payment::from_pool()).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(color), 1);
    }
}

#[test]
fn meekstone_keeps_big_creatures_tapped() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P1, &[MEEKSTONE])
        .battlefield_tapped(P0, &[SERRA_ANGEL, BEAR_CUB])
        .unknown_library(P0, 2)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(angel).unwrap().tapped, "power 4 stays tapped");
    assert!(!s.object(bear).unwrap().tapped);
}

#[test]
fn meteorite_deals_two_when_it_enters_and_taps_for_any_color() {
    let s = Scenario::new()
        .hand(P0, &[METEORITE])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = cast_artifact(&s, &METEORITE);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    let meteorite = s.find_on_battlefield(P0, &METEORITE).unwrap();
    let i = mana_ability_at(&s, meteorite, 0);
    let s = activate_for_mana(&s, P0, meteorite, i, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

#[test]
fn millstone_mills_two() {
    let s = Scenario::new()
        .battlefield(P0, &[MILLSTONE])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let stone = s.find_on_battlefield(P0, &MILLSTONE).unwrap();
    let i = ability_index(&s, stone, "mills two");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            stone,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P1).library.len(), 3);
}

#[test]
fn mind_stone_adds_colorless_and_cashes_in_for_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[MIND_STONE])
        .unknown_library(P0, 2)
        .build();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let i = mana_ability_at(&s, stone, 0);
    let tapped = activate(&s, P0, stone, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Colorless), 1);

    let s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
    let i = ability_index(&s, stone, "Draw a card");
    let s = resolve_top(&activate(&s, P0, stone, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(hand_size(&s, P0), 1);
    assert!(s.find_on_battlefield(P0, &MIND_STONE).is_none());
}

#[test]
fn mirror_of_fate_rebuilds_the_library_from_face_up_exiled_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRROR_OF_FATE])
        .exile(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .exile(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let mirror = s.find_on_battlefield(P0, &MIRROR_OF_FATE).unwrap();
    let bear = exiled(&s, &BEAR_CUB);
    let angel = exiled(&s, &SERRA_ANGEL);
    let i = ability_index(&s, mirror, "face-up exiled");
    let s = resolve_top(&activate(&s, P0, mirror, i, vec![], Payment::default()).unwrap());
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only cards you own"
    );
    let s = choose(&s, P0, vec![bear]);
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 1);
    assert_eq!(
        s.object(library[0]).unwrap().card.oracle_id.as_ref(),
        Some(&BEAR_CUB)
    );
    exiled(&s, &FOREST);
    exiled(&s, &ISLAND);
    exiled(&s, &SAVANNAH_LIONS);
    assert!(s.find_on_battlefield(P0, &MIRROR_OF_FATE).is_none());
}

#[test]
fn moxen_tap_for_their_colors() {
    for (card, color) in [
        (MOX_EMERALD, ManaType::Green),
        (MOX_JET, ManaType::Black),
        (MOX_PEARL, ManaType::White),
        (MOX_RUBY, ManaType::Red),
        (MOX_SAPPHIRE, ManaType::Blue),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let mox = s.find_on_battlefield(P0, &card).unwrap();
        let s = activate(&s, P0, mox, 0, vec![], Payment::from_pool()).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(color), 1, "{card}");
    }
}

#[test]
fn mystic_forge_casts_artifact_and_colorless_spells_from_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[MYSTIC_FORGE])
        .library(P0, &[BRONZE_SABLE, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sable = find_in_library(&s, P0, &BRONZE_SABLE).unwrap();
    let s = resolve_top(&cast_from(&s, P0, sable, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &BRONZE_SABLE).is_some());
    let s = Scenario::new().mana(P0, ManaType::Green, 2).add_to(&s);
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    assert!(
        cast_from(&s, P0, bear, vec![], Payment::from_pool()).is_err(),
        "a green creature isn't cast from the top"
    );
    let forge = s.find_on_battlefield(P0, &MYSTIC_FORGE).unwrap();
    let i = ability_index(&s, forge, "Exile the top card");
    let s = resolve_top(&activate(&s, P0, forge, i, vec![], Payment::default()).unwrap());
    exiled(&s, &BEAR_CUB);
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn nevinyrrals_disk_enters_tapped_and_destroys_artifacts_creatures_and_enchantments() {
    let s = Scenario::new()
        .hand(P0, &[NEVINYRRALS_DISK])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_artifact(&s, &NEVINYRRALS_DISK);
    let disk = s.find_on_battlefield(P0, &NEVINYRRALS_DISK).unwrap();
    assert!(s.object(disk).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(P0, &[NEVINYRRALS_DISK, BEAR_CUB, FOREST])
        .battlefield(P1, &[SERRA_ANGEL, MANALITH])
        .attached(P1, &PACIFISM, P0, &BEAR_CUB)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let disk = s.find_on_battlefield(P0, &NEVINYRRALS_DISK).unwrap();
    let i = ability_index(&s, disk, "Destroy all");
    let s = resolve_top(&activate(&s, P0, disk, i, vec![], Payment::from_pool()).unwrap());
    for card in [NEVINYRRALS_DISK, BEAR_CUB] {
        assert!(s.find_on_battlefield(P0, &card).is_none(), "{card}");
    }
    for card in [SERRA_ANGEL, MANALITH, PACIFISM] {
        assert!(s.find_on_battlefield(P1, &card).is_none(), "{card}");
    }
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

#[test]
fn obelisk_of_undoing_returns_a_permanent_you_own_and_control() {
    let s = Scenario::new()
        .battlefield(P0, &[OBELISK_OF_UNDOING, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let obelisk = s.find_on_battlefield(P0, &OBELISK_OF_UNDOING).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, obelisk, "Return target permanent");
    assert!(
        activate(
            &s,
            P0,
            obelisk,
            i,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            obelisk,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

#[test]
fn obelisk_of_urd_is_convoked_and_pumps_the_chosen_type() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[OBELISK_OF_URD])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let convoke = Payment {
        additional: vec![AdditionalCost::Convoke(vec![bear, lions])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &OBELISK_OF_URD, vec![], convoke));
    let s = name(&s, P0, "Bear");
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(2), Some(1)));
}

#[test]
fn obsianus_golem_is_a_four_six_artifact_creature() {
    let s = Scenario::new().battlefield(P0, &[OBSIANUS_GOLEM]).build();
    let golem = s.find_on_battlefield(P0, &OBSIANUS_GOLEM).unwrap();
    assert_eq!((s.power(golem), s.toughness(golem)), (Some(4), Some(6)));
}

#[test]
fn onulet_gains_two_life_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[ONULET])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let onulet = s.find_on_battlefield(P0, &ONULET).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(onulet)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the dies trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn ornithopter_is_a_zero_two_flyer() {
    let s = Scenario::new().battlefield(P0, &[ORNITHOPTER]).build();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    assert_eq!((s.power(thopter), s.toughness(thopter)), (Some(0), Some(2)));
    assert!(s.has_keyword(thopter, Keyword::Flying));
}

#[test]
fn palladium_myr_adds_two_colorless() {
    let s = Scenario::new().battlefield(P0, &[PALLADIUM_MYR]).build();
    let myr = s.find_on_battlefield(P0, &PALLADIUM_MYR).unwrap();
    let i = mana_ability_at(&s, myr, 0);
    let s = activate(&s, P0, myr, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

#[test]
fn patagia_golem_gains_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[PATAGIA_GOLEM])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let golem = s.find_on_battlefield(P0, &PATAGIA_GOLEM).unwrap();
    assert!(!s.has_keyword(golem, Keyword::Flying));
    let i = ability_index(&s, golem, "gains flying");
    let s = resolve_top(&activate(&s, P0, golem, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(golem, Keyword::Flying));
}

#[test]
fn pattern_matcher_finds_a_card_named_like_another_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[PATTERN_MATCHER])
        .library(P0, &[SAVANNAH_LIONS, PATTERN_MATCHER, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_artifact(&s, &PATTERN_MATCHER);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    let matcher = find_in_library(&s, P0, &PATTERN_MATCHER).unwrap();
    for other in [lions, matcher] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![other],
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "not the name of another creature you control"
        );
    }
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn pendulum_of_patterns_gains_three_and_cashes_in_for_a_card() {
    let s = Scenario::new()
        .hand(P0, &[PENDULUM_OF_PATTERNS])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_artifact(&s, &PENDULUM_OF_PATTERNS);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    let s = Scenario::new().mana(P0, ManaType::Colorless, 5).add_to(&s);
    let pendulum = s.find_on_battlefield(P0, &PENDULUM_OF_PATTERNS).unwrap();
    let i = ability_index(&s, pendulum, "Draw a card");
    let s = resolve_top(&activate(&s, P0, pendulum, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(hand_size(&s, P0), 1);
    assert!(s.find_on_battlefield(P0, &PENDULUM_OF_PATTERNS).is_none());
}

#[test]
fn pentagram_of_the_ages_prevents_the_next_damage_from_the_chosen_source() {
    let s = p1_can_bolt(
        Scenario::new()
            .battlefield(P0, &[PENTAGRAM_OF_THE_AGES, BEAR_CUB])
            .mana(P0, ManaType::Colorless, 4),
    );
    let pentagram = s.find_on_battlefield(P0, &PENTAGRAM_OF_THE_AGES).unwrap();
    let (s, bolt) = p1_bolts(&s, Target::Player(P0));
    let i = ability_index(&s, pentagram, "source of your choice");
    let s = resolve_top(&activate(&s, P0, pentagram, i, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![bolt]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.object(pentagram).unwrap().tapped);
}

#[test]
fn pentavus_enters_with_five_counters_and_trades_them_for_pentavites() {
    let s = Scenario::new()
        .hand(P0, &[PENTAVUS])
        .mana(P0, ManaType::Colorless, 9)
        .build();
    let s = cast_artifact(&s, &PENTAVUS);
    let pentavus = s.find_on_battlefield(P0, &PENTAVUS).unwrap();
    assert_eq!(
        (s.power(pentavus), s.toughness(pentavus)),
        (Some(5), Some(5))
    );
    let i = ability_index(&s, pentavus, "Create a 1/1");
    let s = resolve_top(&activate(&s, P0, pentavus, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(pentavus), Some(4));
    let pentavites = tokens_named(&s, P0, "Pentavite Token");
    assert_eq!(pentavites.len(), 1);
    assert!(s.has_keyword(pentavites[0], Keyword::Flying));
    let i = ability_index(&s, pentavus, "Sacrifice a Pentavite");
    let sacrifice = Payment {
        additional: vec![AdditionalCost::Sacrifice(pentavites[0])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, pentavus, i, vec![], sacrifice).unwrap());
    assert_eq!(s.power(pentavus), Some(5));
    assert!(tokens_named(&s, P0, "Pentavite Token").is_empty());
}

#[test]
fn perilous_vault_exiles_all_nonland_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[PERILOUS_VAULT, BEAR_CUB, FOREST])
        .battlefield(P1, &[SERRA_ANGEL, MANALITH])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let vault = s.find_on_battlefield(P0, &PERILOUS_VAULT).unwrap();
    let i = ability_index(&s, vault, "Exile all nonland");
    let s = resolve_top(&activate(&s, P0, vault, i, vec![], Payment::from_pool()).unwrap());
    for card in [PERILOUS_VAULT, BEAR_CUB, SERRA_ANGEL, MANALITH] {
        exiled(&s, &card);
    }
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

#[test]
fn phyrexian_hulk_is_a_five_four_artifact_creature() {
    let s = Scenario::new().battlefield(P0, &[PHYREXIAN_HULK]).build();
    let hulk = s.find_on_battlefield(P0, &PHYREXIAN_HULK).unwrap();
    assert_eq!((s.power(hulk), s.toughness(hulk)), (Some(5), Some(4)));
}

#[test]
fn phyrexian_vault_sacrifices_a_creature_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_VAULT, BEAR_CUB])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let vault = s.find_on_battlefield(P0, &PHYREXIAN_VAULT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, vault, "Draw a card");
    let sacrifice = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, vault, i, vec![], sacrifice).unwrap());
    assert_eq!(hand_size(&s, P0), 1);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

#[test]
fn pit_trap_destroys_an_attacker_without_flying() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P0, &[PIT_TRAP])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let trap = s.find_on_battlefield(P0, &PIT_TRAP).unwrap();
    let s = attack(&s, P1, &[bear, angel], P0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, trap, "Destroy target attacking");
    assert!(
        activate(
            &s,
            P0,
            trap,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "a flyer"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            trap,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &PIT_TRAP).is_none());
}

#[test]
fn pithing_needle_stops_the_named_sources_non_mana_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[MIND_STONE])
        .hand(P0, &[PITHING_NEEDLE])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_artifact(&s, &PITHING_NEEDLE);
    let s = name(&s, P0, "Mind Stone");
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let draw = ability_index(&s, stone, "Draw a card");
    assert!(activate(&s, P0, stone, draw, vec![], Payment::from_pool()).is_err());
    let mana = mana_ability_at(&s, stone, 0);
    let s = activate(&s, P0, stone, mana, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

#[test]
fn planar_portal_tutors_any_card() {
    let s = Scenario::new()
        .battlefield(P0, &[PLANAR_PORTAL])
        .library(P0, &[FOREST, LIGHTNING_BOLT, ISLAND])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let portal = s.find_on_battlefield(P0, &PLANAR_PORTAL).unwrap();
    let i = ability_index(&s, portal, "Search your library");
    let s = resolve_top(&activate(&s, P0, portal, i, vec![], Payment::from_pool()).unwrap());
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn platinum_angel_keeps_you_in_the_game_at_zero_life() {
    let s = Scenario::new()
        .battlefield(P0, &[PLATINUM_ANGEL])
        .life(P0, 0)
        .build();
    let angel = s.find_on_battlefield(P0, &PLATINUM_ANGEL).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(s.player(P0).in_game());
}

#[test]
fn primal_clay_becomes_a_wall_with_defender() {
    let s = Scenario::new()
        .hand(P0, &[PRIMAL_CLAY])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_artifact(&s, &PRIMAL_CLAY);
    enter_choice_for(&s, &PRIMAL_CLAY);
    let wall = option(&s, P0, 2);
    let clay_wall = wall.find_on_battlefield(P0, &PRIMAL_CLAY).unwrap();
    assert_eq!(
        (wall.power(clay_wall), wall.toughness(clay_wall)),
        (Some(1), Some(6))
    );
    assert!(wall.has_keyword(clay_wall, Keyword::Defender));
    let c = wall.characteristics(clay_wall).unwrap();
    assert!(c.has_subtype("Wall") && c.has_subtype("Shapeshifter"));
    let flyer = option(&s, P0, 1);
    let clay_flyer = flyer.find_on_battlefield(P0, &PRIMAL_CLAY).unwrap();
    assert_eq!(
        (flyer.power(clay_flyer), flyer.toughness(clay_flyer)),
        (Some(2), Some(2))
    );
    assert!(flyer.has_keyword(clay_flyer, Keyword::Flying));
    assert!(
        !flyer
            .characteristics(clay_flyer)
            .unwrap()
            .has_subtype("Wall")
    );
}

#[test]
fn prism_ring_gains_life_for_spells_of_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[PRISM_RING, BEAR_CUB, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast_artifact(&s, &PRISM_RING);
    let s = option(&s, P0, GREEN);
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "red isn't the chosen color");
}

#[test]
fn prismite_turns_two_mana_into_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[PRISMITE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let prismite = s.find_on_battlefield(P0, &PRISMITE).unwrap();
    let i = mana_ability_at(&s, prismite, 0);
    let s = activate_for_mana(&s, P0, prismite, i, Payment::from_pool(), ManaType::Black).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 0);
}

#[test]
fn profane_memento_gains_life_when_an_opponents_creature_card_hits_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[PROFANE_MEMENTO, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "your own creature doesn't count");
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn pyromancers_gauntlet_adds_two_to_red_instant_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[PYROMANCERS_GAUNTLET])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 15);
}

#[test]
fn pyromancers_gauntlet_leaves_a_colorless_sources_damage_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[PYROMANCERS_GAUNTLET])
        .hand(P0, &[METEORITE])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = cast_artifact(&s, &METEORITE);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn quicksilver_amulet_puts_a_creature_from_hand_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[QUICKSILVER_AMULET])
        .hand(P0, &[SERRA_ANGEL, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let amulet = s.find_on_battlefield(P0, &QUICKSILVER_AMULET).unwrap();
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, amulet, "creature card from your hand");
    let s = resolve_top(&activate(&s, P0, amulet, i, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

#[test]
fn ramroller_gets_two_power_with_another_artifact_and_must_attack() {
    let s = Scenario::new().battlefield(P0, &[RAMROLLER]).build();
    let ram = s.find_on_battlefield(P0, &RAMROLLER).unwrap();
    assert_eq!((s.power(ram), s.toughness(ram)), (Some(2), Some(3)));
    let s = Scenario::new()
        .battlefield(P0, &[RAMROLLER, MANALITH])
        .build();
    let ram = s.find_on_battlefield(P0, &RAMROLLER).unwrap();
    assert_eq!((s.power(ram), s.toughness(ram)), (Some(4), Some(3)));
    let s = to_declare_attackers(&s);
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "attacks each combat if able"
    );
    assert!(try_attack(&s, ram).is_ok());
}

#[test]
fn ratchet_bomb_destroys_nonland_permanents_with_its_charge_count() {
    let charge = CounterKind::Named("charge".into());
    let s = Scenario::new().battlefield(P0, &[RATCHET_BOMB]).build();
    let bomb = s.find_on_battlefield(P0, &RATCHET_BOMB).unwrap();
    let i = ability_index(&s, bomb, "Put a charge counter");
    let s = resolve_top(&activate(&s, P0, bomb, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.object(bomb).unwrap().counter(&charge), 1);

    let s = Scenario::new()
        .battlefield(P0, &[RATCHET_BOMB, BEAR_CUB, FOREST])
        .battlefield(P1, &[SAVANNAH_LIONS, MIND_STONE])
        .counters(P0, &RATCHET_BOMB, charge, 2)
        .build();
    let bomb = s.find_on_battlefield(P0, &RATCHET_BOMB).unwrap();
    let i = ability_index(&s, bomb, "Destroy each nonland");
    let s = resolve_top(&activate(&s, P0, bomb, i, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &MIND_STONE).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Passes from the opponent's end step to `player`'s upkeep with its
/// triggers on the stack.
fn to_upkeep_trigger(s: &GameState, player: PlayerId) -> GameState {
    advance_until(s, |s| {
        s.turn.active_player == player
            && s.turn.step == Step::Upkeep
            && (!s.stack.is_empty() || s.pending.is_some())
    })
}

#[test]
fn razormane_masticore_needs_a_discard_each_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[RAZORMANE_MASTICORE])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 5)
        .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = resolve_top(&to_upkeep_trigger(&s, P0));
    let paid = choose(&s, P0, vec![forest]);
    assert!(paid.find_in_graveyard(P0, &FOREST).is_some());
    assert!(paid.find_on_battlefield(P0, &RAZORMANE_MASTICORE).is_some());
    let declined = choose(&s, P0, vec![]);
    assert!(
        declined
            .find_in_graveyard(P0, &RAZORMANE_MASTICORE)
            .is_some()
    );
}

#[test]
fn razormane_masticore_may_deal_three_damage_in_the_draw_step() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .turn(2)
        .battlefield(P0, &[RAZORMANE_MASTICORE])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::Draw);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let yes = option(&s, P0, 1);
    assert_eq!(yes.object(angel).unwrap().damage, 3);
    let no = option(&s, P0, 0);
    assert_eq!(no.object(angel).unwrap().damage, 0);
}

#[test]
fn retributive_wand_pings_and_deals_five_when_it_goes_to_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[RETRIBUTIVE_WAND])
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let wand = s.find_on_battlefield(P0, &RETRIBUTIVE_WAND).unwrap();
    let i = ability_index(&s, wand, "1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wand,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);

    let s = Scenario::new()
        .battlefield(P0, &[RETRIBUTIVE_WAND])
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::White, 2)
        .build();
    let wand = s.find_on_battlefield(P0, &RETRIBUTIVE_WAND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(wand)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 15);
}

/// `ring` on `creature` through P0's upkeep: the creature's P/T after.
fn ring_after_upkeep(ring: &OracleId, creature: &OracleId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, std::slice::from_ref(creature))
        .attached(P0, ring, P0, creature)
        .unknown_library(P0, 5)
        .build();
    let c = s.find_on_battlefield(P0, creature).unwrap();
    let s = to_upkeep_trigger(&s, P0);
    (resolve_top(&s), c)
}

#[test]
fn ring_of_thune_gives_vigilance_and_grows_a_white_creature() {
    let (s, lions) = ring_after_upkeep(&RING_OF_THUNE, &SAVANNAH_LIONS);
    assert!(s.has_keyword(lions, Keyword::Vigilance));
    assert_eq!(s.power(lions), Some(3));
}

#[test]
fn ring_of_kalonia_gives_trample_and_grows_a_green_creature() {
    let (s, bear) = ring_after_upkeep(&RING_OF_KALONIA, &BEAR_CUB);
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert_eq!(s.power(bear), Some(3));
}

#[test]
fn ring_of_valkas_gives_haste_but_no_counter_to_a_green_creature() {
    let (s, bear) = ring_after_upkeep(&RING_OF_VALKAS, &BEAR_CUB);
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert_eq!(s.power(bear), Some(2));
}

#[test]
fn ring_of_evos_isle_grants_hexproof_and_skips_a_green_creature() {
    let (s, bear) = ring_after_upkeep(&RING_OF_EVOS_ISLE, &BEAR_CUB);
    assert_eq!(s.power(bear), Some(2));
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &RING_OF_EVOS_ISLE, P0, &BEAR_CUB)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let ring = s.find_on_battlefield(P0, &RING_OF_EVOS_ISLE).unwrap();
    assert!(!s.has_keyword(bear, Keyword::Hexproof));
    let i = ability_index(&s, ring, "hexproof");
    let s = resolve_top(&activate(&s, P0, ring, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bear, Keyword::Hexproof));
}

#[test]
fn ring_of_xathrid_regenerates_and_grows_a_black_creature() {
    let (s, rats) = ring_after_upkeep(&RING_OF_XATHRID, &BOG_RATS);
    assert_eq!(s.power(rats), Some(2));
    let s = Scenario::new()
        .battlefield(P0, &[BOG_RATS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .attached(P0, &RING_OF_XATHRID, P0, &BOG_RATS)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let rats = s.find_on_battlefield(P0, &BOG_RATS).unwrap();
    let ring = s.find_on_battlefield(P0, &RING_OF_XATHRID).unwrap();
    let m = lands(&s, P0, &MOUNTAIN);
    let i = ability_index(&s, ring, "Regenerate");
    let s = resolve_top(&activate(&s, P0, ring, i, vec![], Payment::tap(&m[..2])).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(rats)],
        Payment::tap(&m[2..]),
    ));
    assert!(s.object(rats).is_some_and(|o| o.tapped), "regenerated");
}

#[test]
fn ring_of_three_wishes_enters_with_three_wishes_and_tutors() {
    let wish = CounterKind::Named("wish".into());
    let s = Scenario::new()
        .hand(P0, &[RING_OF_THREE_WISHES])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RING_OF_THREE_WISHES,
        vec![],
        Payment::from_pool(),
    ));
    let ring = s.find_on_battlefield(P0, &RING_OF_THREE_WISHES).unwrap();
    assert_eq!(s.object(ring).unwrap().counter(&wish), 3);

    let s = Scenario::new()
        .battlefield(P0, &[RING_OF_THREE_WISHES])
        .counters(P0, &RING_OF_THREE_WISHES, wish.clone(), 3)
        .library(P0, &[FOREST, SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let ring = s.find_on_battlefield(P0, &RING_OF_THREE_WISHES).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, ring, "Search your library");
    let s = resolve_top(&activate(&s, P0, ring, i, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.object(ring).unwrap().counter(&wish), 2);
}

#[test]
fn rocket_launcher_pings_then_destroys_itself_at_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ROCKET_LAUNCHER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let launcher = s.find_on_battlefield(P0, &ROCKET_LAUNCHER).unwrap();
    let i = ability_index(&s, launcher, "1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            launcher,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_on_battlefield(P0, &ROCKET_LAUNCHER).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &ROCKET_LAUNCHER).is_some());
}

#[test]
fn rocket_launcher_cant_be_activated_the_turn_it_arrives() {
    let s = Scenario::new()
        .hand(P0, &[ROCKET_LAUNCHER])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROCKET_LAUNCHER,
        vec![],
        Payment::from_pool(),
    ));
    let launcher = s.find_on_battlefield(P0, &ROCKET_LAUNCHER).unwrap();
    let i = ability_index(&s, launcher, "1 damage");
    assert!(
        activate(
            &s,
            P0,
            launcher,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn rod_of_ruin_deals_one_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ROD_OF_RUIN])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let rod = s.find_on_battlefield(P0, &ROD_OF_RUIN).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, rod, "1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rod,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bear).unwrap().damage, 1);
}

#[test]
fn rogues_gloves_may_draw_on_combat_damage_to_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ROGUES_GLOVES, P0, &BEAR_CUB)
        .unknown_library(P0, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&hit_unblocked(&s, bear));
    assert_eq!(hand_size(&option(&s, P0, 1), P0), 1);
    assert_eq!(hand_size(&option(&s, P0, 0), P0), 0);
}

#[test]
fn runed_servitor_makes_each_player_draw_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[RUNED_SERVITOR])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let servitor = s.find_on_battlefield(P0, &RUNED_SERVITOR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(servitor)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!((hand_size(&s, P0), hand_size(&s, P1)), (1, 1));
}

#[test]
fn rusted_sentinel_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[RUSTED_SENTINEL])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUSTED_SENTINEL,
        vec![],
        Payment::from_pool(),
    ));
    let sentinel = s.find_on_battlefield(P0, &RUSTED_SENTINEL).unwrap();
    assert!(s.object(sentinel).unwrap().tapped);
}

#[test]
fn sacred_armory_gives_plus_one_power() {
    let s = Scenario::new()
        .battlefield(P0, &[SACRED_ARMORY, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let armory = s.find_on_battlefield(P0, &SACRED_ARMORY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, armory, "+1/+0");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            armory,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
}

#[test]
fn salvager_of_ruin_returns_a_permanent_card_that_died_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SALVAGER_OF_RUIN, BEAR_CUB])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let salvager = s.find_on_battlefield(P0, &SALVAGER_OF_RUIN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let bear_card = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, salvager, "Return it to your hand");
    assert!(
        activate(
            &s,
            P0,
            salvager,
            i,
            vec![Target::Object(lions)],
            Payment::default()
        )
        .is_err(),
        "the Lions weren't put there this turn"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            salvager,
            i,
            vec![Target::Object(bear_card)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &SALVAGER_OF_RUIN).is_some());
}

#[test]
fn sands_of_delirium_mills_x() {
    let s = Scenario::new()
        .battlefield(P0, &[SANDS_OF_DELIRIUM])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let sands = s.find_on_battlefield(P0, &SANDS_OF_DELIRIUM).unwrap();
    let i = ability_index(&s, sands, "mills X");
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            sands,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
            3,
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

#[test]
fn scepter_of_empires_deals_one_damage_without_the_full_set() {
    let s = Scenario::new()
        .battlefield(P0, &[SCEPTER_OF_EMPIRES, CROWN_OF_EMPIRES])
        .build();
    let scepter = s.find_on_battlefield(P0, &SCEPTER_OF_EMPIRES).unwrap();
    let i = ability_index(&s, scepter, "target player or planeswalker");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            scepter,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn sculpting_steel_enters_as_a_copy_of_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[SCULPTING_STEEL])
        .battlefield(P1, &[MIND_STONE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let stone = s.find_on_battlefield(P1, &MIND_STONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCULPTING_STEEL,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![stone]);
    assert!(s.find_on_battlefield(P0, &MIND_STONE).is_some());
}

#[test]
fn scuttling_doom_engine_evades_small_blockers_and_hits_on_death() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SCUTTLING_DOOM_ENGINE])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let engine = s.find_on_battlefield(P0, &SCUTTLING_DOOM_ENGINE).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[engine], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bear,
                    attacker: engine
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let _ = block(&s, P1, angel, engine);

    let s = Scenario::new()
        .battlefield(P0, &[SCUTTLING_DOOM_ENGINE])
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::White, 2)
        .build();
    let engine = s.find_on_battlefield(P0, &SCUTTLING_DOOM_ENGINE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(engine)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 14);
}

#[test]
fn serpent_generator_makes_poisonous_snakes() {
    let s = Scenario::new()
        .battlefield(P0, &[SERPENT_GENERATOR])
        .mana(P0, ManaType::Colorless, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let generator = s.find_on_battlefield(P0, &SERPENT_GENERATOR).unwrap();
    let i = ability_index(&s, generator, "Snake");
    let s = resolve_top(&activate(&s, P0, generator, i, vec![], Payment::from_pool()).unwrap());
    let snake = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Snake Token")
        .map(|o| o.id)
        .expect("a Snake token");
    let chars = s.characteristics(snake).unwrap();
    assert!(chars.types.contains(&CardType::Artifact) && chars.colors.is_empty());
    assert_eq!((s.power(snake), s.toughness(snake)), (Some(1), Some(1)));
    // Next turn it attacks; its damage gives P1 a poison counter.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_top(&hit_unblocked(&s, snake));
    assert_eq!(s.player(P1).poison(), 1);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn short_sword_gives_plus_one_plus_one() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SHORT_SWORD, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
}

#[test]
fn sigiled_sword_of_valeron_makes_a_knight_and_an_attacking_token() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SIGILED_SWORD_OF_VALERON, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert!(s.characteristics(bear).unwrap().has_subtype("Knight"));
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    let knight = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Knight Token")
        .map(|o| o.id)
        .expect("a Knight token");
    assert!(s.object(knight).unwrap().is_attacking());
    assert!(!s.object(bear).unwrap().tapped);
}

#[test]
fn silent_dart_sacrifices_to_deal_three_damage_to_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SILENT_DART])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let dart = s.find_on_battlefield(P0, &SILENT_DART).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, dart, "3 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            dart,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &SILENT_DART).is_some());
}

#[test]
fn sisays_ring_and_sol_ring_tap_for_two_colorless() {
    for ring in [SISAYS_RING, SOL_RING] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&ring))
            .build();
        let id = s.find_on_battlefield(P0, &ring).unwrap();
        let i = mana_ability_at(&s, id, 0);
        let s = activate(&s, P0, id, i, vec![], Payment::default()).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
    }
}

#[test]
fn skull_catapult_sacrifices_a_creature_for_two_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SKULL_CATAPULT, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let catapult = s.find_on_battlefield(P0, &SKULL_CATAPULT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, catapult, "2 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            catapult,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bear)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

#[test]
fn skull_of_orm_returns_an_enchantment_card() {
    let s = Scenario::new()
        .battlefield(P0, &[SKULL_OF_ORM])
        .graveyard(P0, &[CIRCLE_OF_PROTECTION_RED, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let skull = s.find_on_battlefield(P0, &SKULL_OF_ORM).unwrap();
    let cop = s.find_in_graveyard(P0, &CIRCLE_OF_PROTECTION_RED).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, skull, "enchantment card");
    assert!(
        activate(
            &s,
            P0,
            skull,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            skull,
            i,
            vec![Target::Object(cop)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &CIRCLE_OF_PROTECTION_RED).is_some());
}

#[test]
fn sky_diamond_enters_tapped_and_taps_for_blue() {
    let s = Scenario::new()
        .hand(P0, &[SKY_DIAMOND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SKY_DIAMOND, vec![], Payment::from_pool()));
    let diamond = s.find_on_battlefield(P0, &SKY_DIAMOND).unwrap();
    assert!(s.object(diamond).unwrap().tapped);
    let s = Scenario::new().battlefield(P0, &[SKY_DIAMOND]).build();
    let diamond = s.find_on_battlefield(P0, &SKY_DIAMOND).unwrap();
    let i = mana_ability_at(&s, diamond, 0);
    let s = activate(&s, P0, diamond, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

#[test]
fn skyscanner_flies_and_draws_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[SKYSCANNER])
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SKYSCANNER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let scanner = s.find_on_battlefield(P0, &SKYSCANNER).unwrap();
    assert!(s.has_keyword(scanner, Keyword::Flying));
    assert_eq!(hand_size(&s, P0), 1);
}

#[test]
fn sliver_construct_and_stone_golem_are_vanilla_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SLIVER_CONSTRUCT, STONE_GOLEM])
        .build();
    let sliver = s.find_on_battlefield(P0, &SLIVER_CONSTRUCT).unwrap();
    let golem = s.find_on_battlefield(P0, &STONE_GOLEM).unwrap();
    assert_eq!((s.power(sliver), s.toughness(sliver)), (Some(2), Some(2)));
    assert!(s.characteristics(sliver).unwrap().has_subtype("Sliver"));
    assert_eq!((s.power(golem), s.toughness(golem)), (Some(4), Some(4)));
    assert!(
        s.characteristics(golem)
            .unwrap()
            .has_type(CardType::Artifact)
    );
}

#[test]
fn snake_basket_makes_x_snakes_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[SNAKE_BASKET])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let basket = s.find_on_battlefield(P0, &SNAKE_BASKET).unwrap();
    let i = ability_index(&s, basket, "Snake");
    let s = resolve_top(&activate_x(&s, P0, basket, i, vec![], Payment::from_pool(), 3).unwrap());
    let snakes = tokens_named(&s, P0, "Snake Token");
    assert_eq!(snakes.len(), 3);
    assert!(s.characteristics(snakes[0]).unwrap().colors == vec![Color::Green]);
    assert!(s.find_in_graveyard(P0, &SNAKE_BASKET).is_some());

    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[SNAKE_BASKET])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let basket = s.find_on_battlefield(P0, &SNAKE_BASKET).unwrap();
    assert!(activate_x(&s, P0, basket, i, vec![], Payment::from_pool(), 1).is_err());
}

#[test]
fn sorcerers_strongbox_draws_three_on_a_won_flip() {
    let (mut won, mut lost) = (false, false);
    for seed in 0..16 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[SORCERERS_STRONGBOX])
            .mana(P0, ManaType::Colorless, 2)
            .unknown_library(P0, 5)
            .build();
        let bx = s.find_on_battlefield(P0, &SORCERERS_STRONGBOX).unwrap();
        let i = ability_index(&s, bx, "Flip a coin");
        let s = resolve_top(&activate(&s, P0, bx, i, vec![], Payment::from_pool()).unwrap());
        if s.find_in_graveyard(P0, &SORCERERS_STRONGBOX).is_some() {
            won = true;
            assert_eq!(hand_size(&s, P0), 3);
        } else {
            lost = true;
            assert_eq!(hand_size(&s, P0), 0);
        }
    }
    assert!(won && lost, "both outcomes over 16 seeds");
}

#[test]
fn soul_net_may_pay_one_for_a_life_when_a_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_NET])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(paid.player(P0).life, 21);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).life, 20);
}

#[test]
fn soul_of_new_phyrexia_makes_your_permanents_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_OF_NEW_PHYREXIA, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let soul = s.find_on_battlefield(P0, &SOUL_OF_NEW_PHYREXIA).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(soul, Keyword::Trample));
    let i = ability_index(&s, soul, "{5}: Permanents");
    let s = resolve_top(&activate(&s, P0, soul, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert!(s.has_keyword(soul, Keyword::Indestructible));
    assert!(!s.has_keyword(lions, Keyword::Indestructible));
}

#[test]
fn soul_of_new_phyrexia_works_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[SOUL_OF_NEW_PHYREXIA])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let soul = s.find_in_graveyard(P0, &SOUL_OF_NEW_PHYREXIA).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, soul, "Exile this card");
    let s = resolve_top(&activate(&s, P0, soul, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert!(s.find_in_graveyard(P0, &SOUL_OF_NEW_PHYREXIA).is_none());
}

#[test]
fn sparkhunter_masticore_needs_a_discard_and_hunts_planeswalkers() {
    let s = Scenario::new()
        .hand(P0, &[SPARKHUNTER_MASTICORE, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    assert!(try_cast(&s, P0, &SPARKHUNTER_MASTICORE, vec![], Payment::from_pool()).is_err());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPARKHUNTER_MASTICORE,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::from_pool()
        },
    ));
    assert!(s.find_on_battlefield(P0, &SPARKHUNTER_MASTICORE).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[SPARKHUNTER_MASTICORE])
        .permanent(P1, test_jace())
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let core = s.find_on_battlefield(P0, &SPARKHUNTER_MASTICORE).unwrap();
    let jace = s
        .permanents()
        .find(|o| o.card.name == "Test Jace")
        .unwrap()
        .id;
    let i = ability_index(&s, core, "target planeswalker");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            core,
            i,
            vec![Target::Object(jace)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 2);
    let i = ability_index(&s, core, "indestructible");
    let s = resolve_top(&activate(&s, P0, core, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(core, Keyword::Indestructible));
}

#[test]
fn sparkhunter_masticore_has_protection_from_planeswalkers() {
    let pw = CardDefinition::planeswalker(
        OracleId::new("test-pinger"),
        "Test Pinger",
        "{2}",
        "Jace",
        3,
    )
    .with_ability(Ability::loyalty(
        0,
        vec![TargetSpec::creature()],
        Effect::damage(1, 0),
    ));
    let s = Scenario::new()
        .permanent(P0, pw)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SPARKHUNTER_MASTICORE])
        .build();
    let pinger = s
        .permanents()
        .find(|o| o.card.name == "Test Pinger")
        .unwrap()
        .id;
    let core = s.find_on_battlefield(P1, &SPARKHUNTER_MASTICORE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &s,
            P0,
            pinger,
            0,
            vec![Target::Object(core)],
            Payment::default()
        )
        .is_err()
    );
    assert!(
        activate(
            &s,
            P0,
            pinger,
            0,
            vec![Target::Object(bear)],
            Payment::default()
        )
        .is_ok()
    );
}

#[test]
fn spellbook_removes_the_maximum_hand_size() {
    let s = Scenario::new().battlefield(P0, &[SPELLBOOK]).build();
    assert_eq!(s.max_hand_size(P0), None);
    assert_eq!(s.max_hand_size(P1), Some(7));
}

#[test]
fn staff_of_nin_draws_each_upkeep_and_pings() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[STAFF_OF_NIN])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&to_upkeep_trigger(&s, P0));
    assert_eq!(hand_size(&s, P0), 1);
    let staff = s.find_on_battlefield(P0, &STAFF_OF_NIN).unwrap();
    let i = ability_index(&s, staff, "1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            staff,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn magus_staffs_gain_life_for_their_basic_land_entering() {
    for (staff, land) in [
        (STAFF_OF_THE_DEATH_MAGUS, SWAMP),
        (STAFF_OF_THE_FLAME_MAGUS, MOUNTAIN),
        (STAFF_OF_THE_MIND_MAGUS, ISLAND),
        (STAFF_OF_THE_SUN_MAGUS, PLAINS),
        (STAFF_OF_THE_WILD_MAGUS, FOREST),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&staff))
            .hand(P0, &[land.clone(), SWAMP, PLAINS])
            .build();
        let s = resolve_top(&play_land(&s, P0, &land));
        assert_eq!(s.player(P0).life, 21, "{staff}");
    }
    // Another basic land type doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[STAFF_OF_THE_FLAME_MAGUS])
        .hand(P0, &[FOREST])
        .build();
    let s = play_land(&s, P0, &FOREST);
    assert!(s.stack.is_empty());
}

#[test]
fn staff_of_the_flame_magus_gains_life_when_you_cast_a_red_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[STAFF_OF_THE_FLAME_MAGUS])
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
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    // A green spell doesn't trigger it.
    let s = Scenario::new()
        .battlefield(P0, &[STAFF_OF_THE_FLAME_MAGUS])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn star_compass_adds_a_color_your_basic_lands_could_produce() {
    let s = Scenario::new()
        .battlefield(P0, &[STAR_COMPASS, FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let compass = s.find_on_battlefield(P0, &STAR_COMPASS).unwrap();
    let i = mana_ability_at(&s, compass, 0);
    let green = activate_for_mana(&s, P0, compass, i, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(green.player(P0).mana_pool.get(ManaType::Green), 1);
    assert!(activate_for_mana(&s, P0, compass, i, Payment::default(), ManaType::Red).is_err());

    let s = Scenario::new()
        .hand(P0, &[STAR_COMPASS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &STAR_COMPASS, vec![], Payment::from_pool()));
    let compass = s.find_on_battlefield(P0, &STAR_COMPASS).unwrap();
    assert!(s.object(compass).unwrap().tapped);
}

#[test]
fn steel_golem_stops_you_casting_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[STEEL_GOLEM])
        .hand(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let s = Scenario::new()
        .battlefield(P1, &[STEEL_GOLEM])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn steel_overseer_grows_each_artifact_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[STEEL_OVERSEER, STONE_GOLEM, BEAR_CUB])
        .battlefield(P1, &[SLIVER_CONSTRUCT])
        .build();
    let overseer = s.find_on_battlefield(P0, &STEEL_OVERSEER).unwrap();
    let golem = s.find_on_battlefield(P0, &STONE_GOLEM).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &SLIVER_CONSTRUCT).unwrap();
    let i = ability_index(&s, overseer, "+1/+1 counter");
    let s = resolve_top(&activate(&s, P0, overseer, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.power(overseer), Some(2));
    assert_eq!(s.power(golem), Some(5));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(theirs), Some(2));
}

// ----- Storage Matrix to Tormod's Crypt -----

#[test]
fn storm_cauldron_returns_a_land_tapped_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[STORM_CAULDRON])
        .battlefield(P1, &[MOUNTAIN])
        .active_player(P1)
        .build();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = activate(&s, P1, mountain, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P1).mana_pool.total(), 1, "the mana is still made");
    assert_eq!(s.stack.len(), 1, "the trigger uses the stack");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &MOUNTAIN).is_none());
    assert!(s.find_in_hand(P1, &MOUNTAIN).is_some());
}

#[test]
fn storm_cauldron_lets_each_player_play_an_additional_land() {
    let s = Scenario::new()
        .battlefield(P1, &[STORM_CAULDRON])
        .hand(P0, &[FOREST, MOUNTAIN, ISLAND])
        .build();
    let s = play_land(&s, P0, &FOREST);
    let s = play_land(&s, P0, &MOUNTAIN);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, island).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "only one additional land"
    );
}

#[test]
fn sundial_of_the_infinite_ends_the_turn_only_during_yours() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNDIAL_OF_THE_INFINITE])
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P1, 3)
        .build();
    let sundial = s.find_on_battlefield(P0, &SUNDIAL_OF_THE_INFINITE).unwrap();
    let i = ability_index(&s, sundial, "End the turn");
    let s = resolve_top(&activate(&s, P0, sundial, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.stack.is_empty());
    assert!(
        s.turn.active_player == P1 || s.turn.step == Step::Cleanup,
        "the turn ended: {:?}",
        s.turn.step
    );

    let s = Scenario::new()
        .battlefield(P0, &[SUNDIAL_OF_THE_INFINITE])
        .mana(P0, ManaType::Colorless, 1)
        .active_player(P1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let sundial = s.find_on_battlefield(P0, &SUNDIAL_OF_THE_INFINITE).unwrap();
    let i = ability_index(&s, sundial, "End the turn");
    assert!(activate(&s, P0, sundial, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn suspicious_bookcase_makes_a_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[SUSPICIOUS_BOOKCASE, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bookcase = s.find_on_battlefield(P0, &SUSPICIOUS_BOOKCASE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(bookcase, Keyword::Defender));
    let i = ability_index(&s, bookcase, "can't be blocked");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bookcase,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bookcase).unwrap().tapped);
    assert!(s.cant_be_blocked(bear));
}

#[test]
fn sword_of_vengeance_gives_plus_two_and_four_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SWORD_OF_VENGEANCE, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
    for k in [
        Keyword::FirstStrike,
        Keyword::Vigilance,
        Keyword::Trample,
        Keyword::Haste,
    ] {
        assert!(s.has_keyword(bear, k), "{k:?}");
    }
}

#[test]
fn sword_of_the_animist_fetches_a_tapped_basic_land_on_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SWORD_OF_THE_ANIMIST, P0, &BEAR_CUB)
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    let s = option(&s, P0, 1);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![forest]),
        other => panic!("expected a card choice, got {other:?}"),
    }
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
}

#[test]
fn tanglebloom_gains_one_life() {
    let s = Scenario::new()
        .battlefield(P0, &[TANGLEBLOOM])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bloom = s.find_on_battlefield(P0, &TANGLEBLOOM).unwrap();
    let i = ability_index(&s, bloom, "gain 1 life");
    let s = resolve_top(&activate(&s, P0, bloom, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 21);
    assert!(s.object(bloom).unwrap().tapped);
}

#[test]
fn tawnoss_wand_makes_a_small_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[TAWNOSS_WAND, BEAR_CUB, CRAW_WURM])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let wand = s.find_on_battlefield(P0, &TAWNOSS_WAND).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let i = ability_index(&s, wand, "can't be blocked");
    assert!(
        activate(
            &s,
            P0,
            wand,
            i,
            vec![Target::Object(wurm)],
            Payment::from_pool()
        )
        .is_err(),
        "power 6 is too much"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wand,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.cant_be_blocked(bear));
}

/// "At the beginning of each player's draw step, that player puts the cards
/// in their hand on the bottom of their library in any order, then draws
/// that many cards." On the opponent's turn, the opponent orders them.
#[test]
fn teferis_puzzle_box_swaps_the_active_players_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERIS_PUZZLE_BOX])
        .active_player(P1)
        .turn(2)
        .step(Step::Upkeep)
        .hand(P1, &[BEAR_CUB, FOREST])
        .library(P1, &[SWAMP, ISLAND, MOUNTAIN, PLAINS])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(hand_size(&s, P1), 3, "the draw step's draw comes first");
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::OrderCards {
            cards,
            bottom: true,
        },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected an order, got {:?}", s.pending);
    };
    assert_eq!(player, P1, "that player orders the cards");
    assert_eq!(cards.len(), 3);
    let s = choose(&s, P1, cards.clone());
    let names = |ids: &[ObjectId]| -> Vec<String> {
        ids.iter()
            .map(|id| s.object(*id).unwrap().card.name.clone())
            .collect()
    };
    let mut hand = names(&s.player(P1).hand);
    hand.sort();
    assert_eq!(hand, vec!["Island", "Mountain", "Plains"]);
    let library = names(&s.player(P1).library);
    assert_eq!(library.len(), 3);
    let mut bottom = library.clone();
    bottom.sort();
    assert_eq!(bottom, vec!["Bear Cub", "Forest", "Swamp"]);
    assert_eq!(hand_size(&s, P0), 0, "only that player");
}

/// A hand of just the card drawn in the draw step swaps it for the next.
#[test]
fn teferis_puzzle_box_with_one_card_just_cycles_it() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERIS_PUZZLE_BOX])
        .turn(2)
        .step(Step::Upkeep)
        .library(P0, &[SWAMP, ISLAND])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    let hand: Vec<ObjectId> = s.player(P0).hand.clone();
    assert_eq!(hand.len(), 1);
    assert_eq!(s.object(hand[0]).unwrap().card.name, "Island");
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Swamp");
}

#[test]
fn temple_bell_makes_each_player_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMPLE_BELL])
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let bell = s.find_on_battlefield(P0, &TEMPLE_BELL).unwrap();
    let i = ability_index(&s, bell, "Each player draws");
    let s = resolve_top(&activate(&s, P0, bell, i, vec![], Payment::default()).unwrap());
    assert_eq!(hand_size(&s, P0), 1);
    assert_eq!(hand_size(&s, P1), 1);
}

/// Advances into player 0's next upkeep and resolves Tetravus's triggers,
/// removing `remove` counters and exiling `exile` of its tokens (the first
/// ones offered).
fn tetravus_upkeep(s: &GameState, remove: usize, exile: usize) -> GameState {
    let mut s = advance_until(s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match s.pending.clone() {
            None => resolve_top(&s),
            Some(Decision::EffectChoice {
                choice: EffectChoice::Number { .. },
                ..
            }) => option(&s, P0, remove),
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseObjects { candidates, .. },
                ..
            }) => choose(&s, P0, candidates.into_iter().take(exile).collect()),
            other => panic!("unexpected {other:?}"),
        };
    }
    s
}

fn tetravites(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Tetravite Token")
        .map(|o| o.id)
        .collect()
}

/// "Flying. This creature enters with three +1/+1 counters on it."
#[test]
fn tetravus_enters_with_three_counters() {
    let s = Scenario::new()
        .hand(P0, &[TETRAVUS])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &TETRAVUS, vec![], Payment::from_pool()));
    let tetravus = s.find_on_battlefield(P0, &TETRAVUS).unwrap();
    assert!(s.has_keyword(tetravus, Keyword::Flying));
    assert_eq!(
        s.object(tetravus)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3
    );
}

/// "At the beginning of your upkeep, you may remove any number of +1/+1
/// counters from this creature. If you do, create that many 1/1 colorless
/// Tetravite artifact creature tokens. They each have flying and 'This token
/// can't be enchanted.'" Then "you may exile any number of tokens created
/// with this creature. If you do, put that many +1/+1 counters on this
/// creature."
#[test]
fn tetravus_splits_into_tetravites_and_takes_them_back() {
    let s = Scenario::new()
        .battlefield(P0, &[TETRAVUS, PLAINS])
        .counters(P0, &TETRAVUS, CounterKind::PlusOnePlusOne, 3)
        .hand(P0, &[HOLY_STRENGTH])
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let tetravus = s.find_on_battlefield(P0, &TETRAVUS).unwrap();
    let counters = |s: &GameState| {
        s.object(tetravus)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    // First upkeep: two counters off, two Tetravites (none to exile yet, or
    // those just made are kept).
    let s = tetravus_upkeep(&s, 2, 0);
    assert_eq!(counters(&s), 1);
    let tokens = tetravites(&s);
    assert_eq!(tokens.len(), 2);
    assert!(s.has_keyword(tokens[0], Keyword::Flying));
    assert!(
        s.characteristics(tokens[0])
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    assert_eq!(
        (s.power(tokens[0]), s.toughness(tokens[0])),
        (Some(1), Some(1))
    );
    // "This token can't be enchanted."
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &HOLY_STRENGTH,
            vec![Target::Object(tokens[0])],
            Payment::tap(&[plains])
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &HOLY_STRENGTH,
            vec![Target::Object(tetravus)],
            Payment::tap(&[plains])
        )
        .is_ok(),
        "Tetravus itself can be"
    );
    // Next upkeep: keep the counter, exile one Tetravite for a counter.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = tetravus_upkeep(&s, 0, 1);
    assert_eq!(counters(&s), 2);
    assert_eq!(tetravites(&s).len(), 1);
}

/// Tokens not created with this Tetravus can't be exiled for counters.
#[test]
fn tetravus_ignores_other_tokens() {
    let other = CardDefinition::creature_token("Tetravite", &[], &["Tetravite"], 1, 1);
    let s = Scenario::new()
        .battlefield(P0, &[TETRAVUS])
        .permanent(P0, other)
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 5)
        .build();
    let s = tetravus_upkeep(&s, 0, 5);
    assert_eq!(tetravites(&s).len(), 1, "not exiled");
    assert_eq!(
        s.object(s.find_on_battlefield(P0, &TETRAVUS).unwrap())
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

#[test]
fn tezzerets_gatebreaker_finds_a_blue_or_artifact_card() {
    let s = Scenario::new()
        .hand(P0, &[TEZZERETS_GATEBREAKER])
        .library(
            P0,
            &[
                BEAR_CUB,
                COUNTERSPELL,
                SOL_RING,
                FOREST,
                LIGHTNING_BOLT,
                ISLAND,
            ],
        )
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let counterspell = find_in_library(&s, P0, &COUNTERSPELL).unwrap();
    let sol_ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEZZERETS_GATEBREAKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            let mut c = candidates.clone();
            c.sort();
            let mut want = vec![counterspell, sol_ring];
            want.sort();
            assert_eq!(c, want);
        }
        other => panic!("expected a card choice, got {other:?}"),
    }
    let s = choose(&s, P0, vec![sol_ring]);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 5);
    assert_eq!(
        s.object(library[0]).unwrap().card.oracle_id,
        Some(ISLAND),
        "the sixth card is on top now"
    );
}

#[test]
fn tezzerets_gatebreaker_makes_your_creatures_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERETS_GATEBREAKER, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[CRAW_WURM])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let gatebreaker = s.find_on_battlefield(P0, &TEZZERETS_GATEBREAKER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, gatebreaker, "can't be blocked");
    let s = resolve_top(&activate(&s, P0, gatebreaker, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &TEZZERETS_GATEBREAKER).is_none());
    assert!(s.cant_be_blocked(bear));
    assert!(!s.cant_be_blocked(lions), "only yours");
}

#[test]
fn tezzerets_strider_has_menace_with_a_tezzeret() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERETS_STRIDER])
        .build();
    let strider = s.find_on_battlefield(P0, &TEZZERETS_STRIDER).unwrap();
    assert!(!s.has_keyword(strider, Keyword::Menace));
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERETS_STRIDER, TEZZERET_CRUEL_MACHINIST])
        .build();
    let strider = s.find_on_battlefield(P0, &TEZZERETS_STRIDER).unwrap();
    assert!(s.has_keyword(strider, Keyword::Menace));
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERETS_STRIDER])
        .battlefield(P1, &[TEZZERET_CRUEL_MACHINIST])
        .build();
    let strider = s.find_on_battlefield(P0, &TEZZERETS_STRIDER).unwrap();
    assert!(!s.has_keyword(strider, Keyword::Menace), "not yours");
}
/// "{4}, {T}: For each planeswalker you control, you may activate one of
/// its loyalty abilities once this turn as though none of its loyalty
/// abilities have been activated this turn."
#[test]
fn the_chain_veil_allows_a_second_loyalty_activation() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_CHAIN_VEIL, LILIANA_VESS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let vess = s.find_on_battlefield(P0, &LILIANA_VESS).unwrap();
    let veil = s.find_on_battlefield(P0, &THE_CHAIN_VEIL).unwrap();
    let plus = ability_index(&s, vess, "+1:");
    let plus_one = |s: &GameState| {
        activate(
            s,
            P0,
            vess,
            plus,
            vec![Target::Player(P1)],
            Payment::default(),
        )
    };
    let s = resolve_top(&plus_one(&s).unwrap());
    assert!(plus_one(&s).is_err());
    let i = ability_index(&s, veil, "For each planeswalker");
    let s = resolve_top(&activate(&s, P0, veil, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&plus_one(&s).unwrap());
    assert!(plus_one(&s).is_err(), "one more, not any number");
    assert_eq!(s.object(vess).unwrap().counter(&CounterKind::Loyalty), 7);
}

/// "At the beginning of your end step, if you didn't activate a loyalty
/// ability of a planeswalker this turn, you lose 2 life."
#[test]
fn the_chain_veil_costs_two_life_without_a_loyalty_activation() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_CHAIN_VEIL, LILIANA_VESS])
        .build();
    let end = |s: &GameState| {
        let s = advance_until(s, |s| s.turn.step == Step::End);
        if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        }
    };
    assert_eq!(end(&s).player(P0).life, 18);
    let vess = s.find_on_battlefield(P0, &LILIANA_VESS).unwrap();
    let plus = ability_index(&s, vess, "+1:");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vess,
            plus,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(end(&s).player(P0).life, 20);
}

/// The Chain Veil's rulings: its last ability covers planeswalkers that
/// come under your control later in the turn (rule 611.2c), and each time
/// it resolves allows one more.
#[test]
fn the_chain_veil_covers_a_later_planeswalker_and_adds_up() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_CHAIN_VEIL])
        .hand(P0, &[LILIANA_VESS])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Black, 5)
        .build();
    let veil = s.find_on_battlefield(P0, &THE_CHAIN_VEIL).unwrap();
    let i = ability_index(&s, veil, "For each planeswalker");
    let s = resolve_top(&activate(&s, P0, veil, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(&s, P0, &LILIANA_VESS, vec![], Payment::from_pool()));
    let vess = s.find_on_battlefield(P0, &LILIANA_VESS).unwrap();
    let plus = ability_index(&s, vess, "+1:");
    let plus_one = |s: &GameState| {
        activate(
            s,
            P0,
            vess,
            plus,
            vec![Target::Player(P1)],
            Payment::default(),
        )
    };
    let s = resolve_top(&plus_one(&s).unwrap());
    let s = resolve_top(&plus_one(&s).unwrap());
    assert!(plus_one(&s).is_err(), "once, plus one more");
    assert_eq!(s.object(vess).unwrap().counter(&CounterKind::Loyalty), 7);
}

#[test]
fn the_hive_makes_a_wasp() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_HIVE])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let hive = s.find_on_battlefield(P0, &THE_HIVE).unwrap();
    let i = ability_index(&s, hive, "Wasp");
    let s = resolve_top(&activate(&s, P0, hive, i, vec![], Payment::from_pool()).unwrap());
    let wasp = s.find_on_battlefield_named(P0, "Wasp").unwrap();
    assert!(s.has_keyword(wasp, Keyword::Flying));
    assert_eq!((s.power(wasp), s.toughness(wasp)), (Some(1), Some(1)));
}

#[test]
fn thran_golem_grows_while_enchanted() {
    let s = Scenario::new().battlefield(P0, &[THRAN_GOLEM]).build();
    let golem = s.find_on_battlefield(P0, &THRAN_GOLEM).unwrap();
    assert_eq!((s.power(golem), s.toughness(golem)), (Some(3), Some(3)));
    assert!(!s.has_keyword(golem, Keyword::Flying));
    let s = Scenario::new()
        .battlefield(P0, &[THRAN_GOLEM])
        .attached(P0, &HOLY_STRENGTH, P0, &THRAN_GOLEM)
        .build();
    let golem = s.find_on_battlefield(P0, &THRAN_GOLEM).unwrap();
    // +1/+2 from Holy Strength, +2/+2 from itself.
    assert_eq!((s.power(golem), s.toughness(golem)), (Some(6), Some(7)));
    for k in [Keyword::Flying, Keyword::FirstStrike, Keyword::Trample] {
        assert!(s.has_keyword(golem, k), "{k:?}");
    }
}

#[test]
fn throne_of_bone_may_pay_one_for_a_life_on_a_black_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[THRONE_OF_BONE])
        .hand(P0, &[DARK_RITUAL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P0, &DARK_RITUAL, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the trigger is above the spell");
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn throne_of_empires_makes_one_soldier_or_five_with_the_set() {
    let soldiers = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Soldier Token")
            .count()
    };
    let s = Scenario::new()
        .battlefield(P0, &[THRONE_OF_EMPIRES, CROWN_OF_EMPIRES])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let throne = s.find_on_battlefield(P0, &THRONE_OF_EMPIRES).unwrap();
    let i = ability_index(&s, throne, "Soldier");
    let s = resolve_top(&activate(&s, P0, throne, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(soldiers(&s), 1);

    let s = Scenario::new()
        .battlefield(
            P0,
            &[THRONE_OF_EMPIRES, CROWN_OF_EMPIRES, SCEPTER_OF_EMPIRES],
        )
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let throne = s.find_on_battlefield(P0, &THRONE_OF_EMPIRES).unwrap();
    let s = resolve_top(&activate(&s, P0, throne, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(soldiers(&s), 5);
}

fn throwing_knife_attack() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &THROWING_KNIFE, P0, &BEAR_CUB)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(lions)])
    } else {
        s
    };
    (resolve_top(&s), lions)
}

#[test]
fn throwing_knife_may_be_sacrificed_for_two_damage() {
    let (s, lions) = throwing_knife_attack();
    let knife = s.find_on_battlefield(P0, &THROWING_KNIFE).unwrap();
    let s = choose(&s, P0, vec![knife]);
    assert!(s.find_on_battlefield(P0, &THROWING_KNIFE).is_none());
    assert!(s.object(lions).is_none(), "2 damage kills a 2/1");
}

#[test]
fn throwing_knife_stays_when_not_sacrificed() {
    let (s, lions) = throwing_knife_attack();
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &THROWING_KNIFE).is_some());
    assert!(s.object(lions).is_some());
}

#[test]
fn time_bomb_ticks_up_each_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[TIME_BOMB])
        .unknown_library(P0, 5)
        .build();
    let bomb = s.find_on_battlefield(P0, &TIME_BOMB).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(
        s.object(bomb)
            .unwrap()
            .counter(&CounterKind::Named("time".into())),
        1
    );
}

#[test]
fn time_bomb_deals_its_counters_to_each_creature_and_player() {
    let s = Scenario::new()
        .battlefield(P0, &[TIME_BOMB, BEAR_CUB])
        .battlefield(P1, &[CRAW_WURM])
        .counters(P0, &TIME_BOMB, CounterKind::Named("time".into()), 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bomb = s.find_on_battlefield(P0, &TIME_BOMB).unwrap();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let i = ability_index(&s, bomb, "each creature and each player");
    let s = resolve_top(&activate(&s, P0, bomb, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &TIME_BOMB).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(s.object(wurm).unwrap().damage, 2);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn tormods_crypt_exiles_a_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[TORMODS_CRYPT])
        .graveyard(P1, &[BEAR_CUB, LIGHTNING_BOLT])
        .graveyard(P0, &[CRAW_WURM])
        .build();
    let crypt = s.find_on_battlefield(P0, &TORMODS_CRYPT).unwrap();
    let i = ability_index(&s, crypt, "Exile target player's graveyard");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            crypt,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.player(P1).graveyard.is_empty());
    assert!(s.find_in_graveyard(P0, &CRAW_WURM).is_some());
    assert!(s.find_in_graveyard(P0, &TORMODS_CRYPT).is_some());
}

// ----- Trading Post to Yotian Soldier -----

#[test]
fn trading_post_has_four_trades() {
    let s = Scenario::new()
        .battlefield(P0, &[TRADING_POST, BEAR_CUB, SOL_RING])
        .hand(P0, &[FOREST])
        .graveyard(P0, &[ORNITHOPTER])
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 2)
        .build();
    let post = s.find_on_battlefield(P0, &TRADING_POST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let thopter = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();

    let i = ability_index(&s, post, "Discard a card");
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::from_pool()
    };
    let gained = resolve_top(&activate(&s, P0, post, i, vec![], pay).unwrap());
    assert_eq!(gained.player(P0).life, 24);
    assert!(gained.find_in_graveyard(P0, &FOREST).is_some());

    let i = ability_index(&s, post, "Goat");
    let goat = resolve_top(&activate(&s, P0, post, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(goat.player(P0).life, 19);
    let token = goat.find_on_battlefield_named(P0, "Goat Token").unwrap();
    assert_eq!(
        (goat.power(token), goat.toughness(token)),
        (Some(0), Some(1))
    );

    let i = ability_index(&s, post, "Sacrifice a creature");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::from_pool()
    };
    let returned =
        resolve_top(&activate(&s, P0, post, i, vec![Target::Object(thopter)], pay).unwrap());
    assert!(returned.find_in_hand(P0, &ORNITHOPTER).is_some());
    assert!(returned.find_on_battlefield(P0, &BEAR_CUB).is_none());

    let i = ability_index(&s, post, "Sacrifice an artifact");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(ring)],
        ..Payment::from_pool()
    };
    let drew = resolve_top(&activate(&s, P0, post, i, vec![], pay).unwrap());
    assert_eq!(hand_size(&drew, P0), 2);
    assert!(drew.find_on_battlefield(P0, &SOL_RING).is_none());
}

#[test]
fn transmogrifying_wand_turns_a_creature_into_an_ox_for_its_controller() {
    let s = Scenario::new()
        .hand(P0, &[TRANSMOGRIFYING_WAND])
        .battlefield(P1, &[CRAW_WURM])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRANSMOGRIFYING_WAND,
        vec![],
        Payment::from_pool(),
    ));
    let wand = s.find_on_battlefield(P0, &TRANSMOGRIFYING_WAND).unwrap();
    let charge = CounterKind::Named("charge".into());
    assert_eq!(s.object(wand).unwrap().counter(&charge), 3);
    let i = ability_index(&s, wand, "Destroy target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wand,
            i,
            vec![Target::Object(wurm)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(wurm).is_none());
    assert_eq!(s.object(wand).unwrap().counter(&charge), 2);
    let ox = s.find_on_battlefield_named(P1, "Ox Token").unwrap();
    assert_eq!((s.power(ox), s.toughness(ox)), (Some(2), Some(4)));
    assert!(s.find_on_battlefield_named(P0, "Ox Token").is_none());
}

#[test]
fn transmogrifying_wand_is_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[TRANSMOGRIFYING_WAND])
        .counters(
            P0,
            &TRANSMOGRIFYING_WAND,
            CounterKind::Named("charge".into()),
            1,
        )
        .battlefield(P1, &[CRAW_WURM])
        .mana(P0, ManaType::Colorless, 1)
        .step(Step::Upkeep)
        .build();
    let wand = s.find_on_battlefield(P0, &TRANSMOGRIFYING_WAND).unwrap();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let i = ability_index(&s, wand, "Destroy target creature");
    assert!(
        activate(
            &s,
            P0,
            wand,
            i,
            vec![Target::Object(wurm)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn triskelion_enters_with_three_counters_and_shoots_them() {
    let s = Scenario::new()
        .hand(P0, &[TRISKELION])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &TRISKELION, vec![], Payment::from_pool()));
    let trisk = s.find_on_battlefield(P0, &TRISKELION).unwrap();
    assert_eq!((s.power(trisk), s.toughness(trisk)), (Some(4), Some(4)));
    let i = ability_index(&s, trisk, "deals 1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            trisk,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert_eq!((s.power(trisk), s.toughness(trisk)), (Some(3), Some(3)));
}

#[test]
fn tyrants_machine_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[TYRANTS_MACHINE])
        .battlefield(P1, &[CRAW_WURM])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let machine = s.find_on_battlefield(P0, &TYRANTS_MACHINE).unwrap();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let i = ability_index(&s, machine, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            machine,
            i,
            vec![Target::Object(wurm)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(wurm).unwrap().tapped);
}

#[test]
fn ugin_plus_two_deals_three_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[UGIN_THE_SPIRIT_DRAGON])
        .build();
    let ugin = s.find_on_battlefield(P0, &UGIN_THE_SPIRIT_DRAGON).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ugin,
            0,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.object(ugin).unwrap().counter(&CounterKind::Loyalty), 9);
}

#[test]
fn ugin_minus_x_exiles_colored_permanents_up_to_x() {
    let s = Scenario::new()
        .battlefield(P0, &[UGIN_THE_SPIRIT_DRAGON, SOL_RING, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS, CRAW_WURM, FOREST])
        .build();
    let ugin = s.find_on_battlefield(P0, &UGIN_THE_SPIRIT_DRAGON).unwrap();
    let s = resolve_top(&activate_x(&s, P0, ugin, 1, vec![], Payment::default(), 2).unwrap());
    assert_eq!(s.object(ugin).unwrap().counter(&CounterKind::Loyalty), 5);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some(), "colorless");
    assert!(
        s.find_on_battlefield(P1, &FOREST).is_some(),
        "colorless land"
    );
    assert!(
        s.find_on_battlefield(P1, &CRAW_WURM).is_some(),
        "mana value 6"
    );
    assert!(
        s.find_on_battlefield(P0, &UGIN_THE_SPIRIT_DRAGON).is_some(),
        "Ugin is colorless"
    );
}

#[test]
fn ugin_minus_ten_refills_and_deploys() {
    let s = Scenario::new()
        .battlefield(P0, &[UGIN_THE_SPIRIT_DRAGON])
        .counters(P0, &UGIN_THE_SPIRIT_DRAGON, CounterKind::Loyalty, 3)
        .library(
            P0,
            &[
                BEAR_CUB,
                CRAW_WURM,
                LIGHTNING_BOLT,
                FOREST,
                SOL_RING,
                COUNTERSPELL,
                ISLAND,
            ],
        )
        .build();
    let ugin = s.find_on_battlefield(P0, &UGIN_THE_SPIRIT_DRAGON).unwrap();
    let s = resolve_top(&activate(&s, P0, ugin, 2, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 27);
    assert_eq!(hand_size(&s, P0), 7);
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let wurm = s.find_in_hand(P0, &CRAW_WURM).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            assert_eq!(candidates.len(), 5, "not the instants");
            assert!(!candidates.contains(&bolt));
        }
        other => panic!("expected a card choice, got {other:?}"),
    }
    let s = choose(&s, P0, vec![bear, wurm, forest]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &CRAW_WURM).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(hand_size(&s, P0), 4);
}

#[test]
fn ur_golems_eye_taps_for_two_colorless() {
    let s = Scenario::new().battlefield(P0, &[UR_GOLEMS_EYE]).build();
    let eye = s.find_on_battlefield(P0, &UR_GOLEMS_EYE).unwrap();
    let s = activate(&s, P0, eye, 0, vec![], Payment::default()).unwrap();
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

#[test]
fn veterans_sidearm_and_vulshok_morningstar_pump_the_equipped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .attached(P0, &VETERANS_SIDEARM, P0, &BEAR_CUB)
        .attached(P0, &VULSHOK_MORNINGSTAR, P0, &SAVANNAH_LIONS)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(4), Some(3)));
}

#[test]
fn vial_of_dragonfire_deals_two_to_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[VIAL_OF_DRAGONFIRE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let vial = s.find_on_battlefield(P0, &VIAL_OF_DRAGONFIRE).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, vial, "2 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vial,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &VIAL_OF_DRAGONFIRE).is_none());
    assert!(s.object(bear).is_none());
}

#[test]
fn vial_of_poison_grants_deathtouch_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[VIAL_OF_POISON, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let vial = s.find_on_battlefield(P0, &VIAL_OF_POISON).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, vial, "deathtouch");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vial,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &VIAL_OF_POISON).is_none());
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
    let s = Scenario::new().unknown_library(P1, 2).add_to(&s);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.has_keyword(bear, Keyword::Deathtouch));
}

#[test]
fn voltaic_key_untaps_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[VOLTAIC_KEY, SOL_RING, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let key = s.find_on_battlefield(P0, &VOLTAIC_KEY).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = activate(&s, P0, ring, 0, vec![], Payment::default()).unwrap();
    assert!(s.object(ring).unwrap().tapped);
    let i = ability_index(&s, key, "Untap target artifact");
    assert!(
        activate(
            &s,
            P0,
            key,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "not an artifact"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            key,
            i,
            vec![Target::Object(ring)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!s.object(ring).unwrap().tapped);
}

#[test]
fn wall_of_spears_is_a_first_strike_defender() {
    let s = Scenario::new().battlefield(P0, &[WALL_OF_SPEARS]).build();
    let wall = s.find_on_battlefield(P0, &WALL_OF_SPEARS).unwrap();
    assert!(s.has_keyword(wall, Keyword::Defender));
    assert!(s.has_keyword(wall, Keyword::FirstStrike));
    let s = to_declare_attackers(&s);
    assert!(try_attack(&s, wall).is_err());
}

fn wand_of_denial_look(top: OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[WAND_OF_DENIAL])
        .library(P1, &[top, FOREST])
        .build();
    let wand = s.find_on_battlefield(P0, &WAND_OF_DENIAL).unwrap();
    let i = ability_index(&s, wand, "Look at the top card");
    resolve_top(
        &activate(
            &s,
            P0,
            wand,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    )
}

#[test]
fn wand_of_denial_mills_a_nonland_card_for_two_life() {
    let s = wand_of_denial_look(BEAR_CUB);
    assert!(s.pending.is_some(), "you may pay 2 life");
    let s = pay(&s, P0, Some(Payment::default()));
    assert_eq!(s.player(P0).life, 18);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).library.len(), 1);
}

#[test]
fn wand_of_denial_may_decline_and_leaves_lands() {
    let s = wand_of_denial_look(BEAR_CUB);
    let s = pay(&s, P0, None);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).library.len(), 2);

    let s = wand_of_denial_look(ISLAND);
    assert!(s.pending.is_none(), "a land can't be milled");
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).library.len(), 2);
}

#[test]
fn war_horn_pumps_your_attacking_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WAR_HORN, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(bear), Some(2));
    let s = attack(&s, P0, &[bear], P1);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert_eq!(s.power(lions), Some(2), "not attacking");
}

#[test]
fn warlords_axe_gives_plus_three_plus_one() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &WARLORDS_AXE, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(3)));
}

#[test]
fn whispersilk_cloak_gives_shroud_and_unblockability() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &WHISPERSILK_CLOAK, P0, &BEAR_CUB)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(bear, Keyword::Shroud));
    assert!(s.cant_be_blocked(bear));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn will_forged_golem_can_be_convoked() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[WILL_FORGED_GOLEM])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let convoke = Payment {
        additional: vec![AdditionalCost::Convoke(vec![bear, lions])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &WILL_FORGED_GOLEM, vec![], convoke));
    let golem = s.find_on_battlefield(P0, &WILL_FORGED_GOLEM).unwrap();
    assert_eq!((s.power(golem), s.toughness(golem)), (Some(4), Some(4)));
    assert!(s.object(bear).unwrap().tapped);
    assert!(s.object(lions).unwrap().tapped);
}

#[test]
fn wooden_sphere_may_pay_one_for_a_life_on_a_green_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[WOODEN_SPHERE])
        .hand(P1, &[GIANT_GROWTH])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .active_player(P1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "any player's green spell");
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn wurms_tooth_may_gain_a_life_on_a_green_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[WURMS_TOOTH, BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn worldslayer_destroys_every_other_permanent_on_a_hit() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, FOREST, SOL_RING])
        .attached(P0, &WORLDSLAYER, P0, &BEAR_CUB)
        .battlefield(P1, &[CRAW_WURM, ISLAND])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = hit_unblocked(&s, bear);
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&s);
    let left: Vec<_> = s.permanents().map(|o| o.card.name.clone()).collect();
    assert_eq!(left, vec!["Worldslayer".to_string()]);
}

#[test]
fn yotian_soldier_has_vigilance() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[YOTIAN_SOLDIER])
        .build();
    let soldier = s.find_on_battlefield(P0, &YOTIAN_SOLDIER).unwrap();
    assert_eq!((s.power(soldier), s.toughness(soldier)), (Some(1), Some(4)));
    let s = attack(&s, P0, &[soldier], P1);
    assert!(!s.object(soldier).unwrap().tapped);
}

// ----- Rulings ----------------------------------------------------------------

/// P1's draw step with P0's Howling Mine on the stack as a trigger.
fn howling_mine_in_p1s_draw_step() -> GameState {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::Upkeep)
        .battlefield(P0, &[HOWLING_MINE, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[TWITCH])
        .unknown_library(P0, 3)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw && !s.stack.is_empty());
    act(&s, GameAction::pass(P1))
}

#[test]
fn howling_mine_gives_the_extra_card_in_an_opponents_draw_step() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::Upkeep)
        .battlefield(P0, &[HOWLING_MINE])
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(hand_size(&s, P1), 2);
    assert_eq!(hand_size(&s, P0), 0);
}

#[test]
fn howling_mine_tapped_after_it_triggered_gives_nothing() {
    // Ruling: the untapped state is checked again as the trigger resolves.
    let s = howling_mine_in_p1s_draw_step();
    let mine = s.find_on_battlefield(P0, &HOWLING_MINE).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(
        &s,
        P0,
        &TWITCH,
        vec![Target::Object(mine)],
        Payment::tap(&islands),
    );
    let s = resolve_top(&s);
    // "You may tap or untap": yes, then tap.
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    assert!(s.object(mine).unwrap().tapped);
    let s = settle(&s);
    assert_eq!(hand_size(&s, P1), 1, "only the draw step's own card");
}

#[test]
fn howling_mine_that_left_still_counts_as_untapped() {
    // Ruling: its last known state is used if it left the battlefield.
    let s = howling_mine_in_p1s_draw_step();
    let mine = s.find_on_battlefield(P0, &HOWLING_MINE).unwrap();
    let s = Scenario::new()
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .add_to(&s);
    let s = cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &HOWLING_MINE).is_none());
    assert_eq!(hand_size(&s, P1), 2);
}

#[test]
fn legacy_weapon_discarded_is_shuffled_into_the_library() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[LEGACY_WEAPON, BEAR_CUB])
        .hand(P1, &[MIND_ROT])
        .mana(P1, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &MIND_ROT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let weapon = s.find_in_hand(P0, &LEGACY_WEAPON);
    let cub = s.find_in_hand(P0, &BEAR_CUB);
    let s = match &s.pending {
        Some(Decision::Discard { count, .. }) => {
            let ids: Vec<ObjectId> = [weapon, cub].into_iter().flatten().take(*count).collect();
            choose(&s, P0, ids)
        }
        _ => s,
    };
    assert!(s.find_in_graveyard(P0, &LEGACY_WEAPON).is_none());
    assert!(find_in_library(&s, P0, &LEGACY_WEAPON).is_some());
}

#[test]
fn legacy_weapon_countered_is_shuffled_into_the_library() {
    let s = Scenario::new()
        .hand(P0, &[LEGACY_WEAPON])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Colorless, 7)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &LEGACY_WEAPON, vec![], Payment::from_pool());
    let weapon = s.stack.last().unwrap().source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(weapon)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &LEGACY_WEAPON).is_none());
    assert!(find_in_library(&s, P0, &LEGACY_WEAPON).is_some());
}

#[test]
fn pithing_needle_stops_cycling_from_hand() {
    // Ruling: it affects cards in any zone, a card in hand included.
    let s = Scenario::new()
        .hand(P0, &[PITHING_NEEDLE, LONELY_SANDBAR])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let sandbar = s.find_in_hand(P0, &LONELY_SANDBAR).unwrap();
    let cycle = ability_index(&s, sandbar, "Cycling");
    assert!(
        activate(
            &s,
            P0,
            sandbar,
            cycle,
            vec![],
            Payment::from_pool().with_pool(vec![1])
        )
        .is_ok()
    );
    let s = cast_artifact(&s, &PITHING_NEEDLE);
    let s = name(&s, P0, "Lonely Sandbar");
    let sandbar = s.find_in_hand(P0, &LONELY_SANDBAR).unwrap();
    assert!(activate(&s, P0, sandbar, cycle, vec![], Payment::from_pool()).is_err());
}

#[test]
fn platinum_angel_keeps_you_in_the_game_with_an_empty_library() {
    let s = Scenario::new()
        .battlefield(P0, &[PLATINUM_ANGEL])
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.player(P0).in_game());
}

#[test]
fn platinum_angel_keeps_you_in_the_game_with_ten_poison_counters() {
    let mut s = Scenario::new().battlefield(P0, &[PLATINUM_ANGEL]).build();
    s.player_mut(P0).set_poison(10);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(s.player(P0).in_game());
}

#[test]
fn platinum_angel_ignores_phages_combat_damage_loss() {
    let s = Scenario::new()
        .battlefield(P0, &[PHAGE_THE_UNTOUCHABLE])
        .battlefield(P1, &[PLATINUM_ANGEL])
        .build();
    let phage = s.find_on_battlefield(P0, &PHAGE_THE_UNTOUCHABLE).unwrap();
    let s = hit_unblocked(&s, phage);
    let s = settle(&s);
    assert!(s.player(P1).in_game());
}

#[test]
fn platinum_angel_ignores_mortal_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[MORTAL_COMBAT])
        .battlefield(P1, &[PLATINUM_ANGEL])
        .graveyard(P0, &vec![BEAR_CUB; 20])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .active_player(P1)
        .turn(2)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    let s = settle(&s);
    assert!(s.player(P1).in_game());
}

#[test]
fn coat_of_arms_counts_a_creature_sharing_several_types_once() {
    // Ruling: it counts creatures, not shared types.
    let s = Scenario::new()
        .battlefield(P0, &[COAT_OF_ARMS, LOYAL_SENTRY, KJELDORAN_ROYAL_GUARD])
        .build();
    let sentry = s.find_on_battlefield(P0, &LOYAL_SENTRY).unwrap();
    let guard = s.find_on_battlefield(P0, &KJELDORAN_ROYAL_GUARD).unwrap();
    assert_eq!((s.power(sentry), s.toughness(sentry)), (Some(2), Some(2)));
    assert_eq!((s.power(guard), s.toughness(guard)), (Some(3), Some(6)));
}

#[test]
fn citanul_flute_with_x_zero_finds_only_a_mana_value_zero_creature() {
    // Ruling: X can be zero; here nothing in the library qualifies.
    let s = Scenario::new()
        .battlefield(P0, &[CITANUL_FLUTE])
        .library(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let flute = s.find_on_battlefield(P0, &CITANUL_FLUTE).unwrap();
    let i = ability_index(&s, flute, "Search your library");
    let s = resolve_top(&activate_x(&s, P0, flute, i, vec![], Payment::default(), 0).unwrap());
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert_eq!(hand_size(&s, P0), 0);
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn citanul_flute_may_find_nothing_even_with_a_creature_available() {
    let s = Scenario::new()
        .battlefield(P0, &[CITANUL_FLUTE])
        .library(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let flute = s.find_on_battlefield(P0, &CITANUL_FLUTE).unwrap();
    let i = ability_index(&s, flute, "Search your library");
    let s = resolve_top(&activate_x(&s, P0, flute, i, vec![], Payment::from_pool(), 2).unwrap());
    let s = choose(&s, P0, vec![]);
    assert_eq!(hand_size(&s, P0), 0);
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn sculpting_steel_may_decline_to_copy() {
    let s = Scenario::new()
        .hand(P0, &[SCULPTING_STEEL])
        .battlefield(P1, &[MIND_STONE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCULPTING_STEEL,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &SCULPTING_STEEL).is_some());
    assert!(s.find_on_battlefield(P0, &MIND_STONE).is_none());
}

#[test]
fn sculpting_steel_copying_a_copy_becomes_the_original() {
    let s = Scenario::new()
        .hand(P0, &[SCULPTING_STEEL, SCULPTING_STEEL])
        .battlefield(P1, &[MIND_STONE])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let stone = s.find_on_battlefield(P1, &MIND_STONE).unwrap();
    let first = s.find_in_hand(P0, &SCULPTING_STEEL).unwrap();
    let s = resolve_top(&cast_from(&s, P0, first, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![stone]);
    let copy = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let second = s.find_in_hand(P0, &SCULPTING_STEEL).unwrap();
    let s = resolve_top(&cast_from(&s, P0, second, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![copy]);
    assert_eq!(s.find_all_on_battlefield(P0, &MIND_STONE).len(), 2);
}

#[test]
fn sculpting_steel_entering_as_a_copy_triggers_the_copied_enters_ability() {
    let s = Scenario::new()
        .hand(P0, &[SCULPTING_STEEL])
        .battlefield(P1, &[ALCHEMISTS_VIAL])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let vial = s.find_on_battlefield(P1, &ALCHEMISTS_VIAL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCULPTING_STEEL,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![vial]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &ALCHEMISTS_VIAL).is_some());
    assert_eq!(hand_size(&s, P0), 1, "the copy's enters trigger drew");
}

#[test]
fn chimeric_staff_reactivated_sets_a_new_size_under_an_earlier_shrink() {
    // Rule 613.4: the base size set by the later activation (7b) is changed by
    // the earlier -1/-1 (7c) whatever their timestamps.
    let shrink = CardDefinition::instant(OracleId::new("test-shrink"), "Test Shrink", "{0}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -1, -1));
    let s = Scenario::new()
        .battlefield(P0, &[CHIMERIC_STAFF])
        .card_in_hand(P0, shrink)
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let staff = s.find_on_battlefield(P0, &CHIMERIC_STAFF).unwrap();
    let i = ability_index(&s, staff, "X/X Construct");
    let s = resolve_top(&activate_x(&s, P0, staff, i, vec![], Payment::from_pool(), 3).unwrap());
    let spell = s.player(P0).hand[0];
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            spell,
            vec![Target::Object(staff)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(staff), s.toughness(staff)), (Some(2), Some(2)));
    let s = resolve_top(&activate_x(&s, P0, staff, i, vec![], Payment::from_pool(), 5).unwrap());
    assert_eq!((s.power(staff), s.toughness(staff)), (Some(4), Some(4)));
}

/// Chromatic Sphere draws, so its ability isn't a mana ability (rule 605.1a):
/// it goes on the stack, can be responded to, and draws only on resolution.
#[test]
fn chromatic_sphere_uses_the_stack() {
    let s = Scenario::new()
        .battlefield(P0, &[CHROMATIC_SPHERE])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let index = ability_index(&s, sphere, "Add one mana of any color");
    let s = activate(&s, P0, sphere, index, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1, "on the stack, not resolved at once");
    assert_eq!(hand_size(&s, P0), 0);
    let s = resolve_top(&s);
    let s = option(&s, P0, 3);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(hand_size(&s, P0), 1);
    assert!(s.find_on_battlefield(P0, &CHROMATIC_SPHERE).is_none());
}

fn vat_exiled(s: &GameState, name: &str) -> bool {
    s.exile
        .iter()
        .any(|o| s.characteristics(*o).is_some_and(|c| c.name == name))
}

fn bolt(s: &GameState, target: ObjectId) -> GameState {
    resolve_top(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

/// Mimic Vat: the second imprint returns the first card to the graveyard;
/// the token copy has haste as an effect (not a copiable value).
#[test]
fn mimic_vat_imprints_and_copies_with_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[MIMIC_VAT, BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = option(&resolve_top(&bolt(&s, bear)), P0, 1);
    assert!(vat_exiled(&s, "Bear Cub"), "{:?}", s.pending);
    let s = option(&resolve_top(&bolt(&s, lions)), P0, 1);
    assert!(vat_exiled(&s, "Savannah Lions"));
    assert!(!vat_exiled(&s, "Bear Cub"), "returned to the graveyard");
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let vat = s.find_on_battlefield(P0, &MIMIC_VAT).unwrap();
    let index = ability_index(&s, vat, "Create a token");
    let s = resolve_top(&activate(&s, P0, vat, index, vec![], Payment::from_pool()).unwrap());
    let token = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(token, Keyword::Haste));
}

/// Mimic Vat: if the card left the graveyard, the ability does nothing and
/// the imprinted card stays.
#[test]
fn mimic_vat_does_nothing_if_the_card_left_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[MIMIC_VAT, BEAR_CUB, SAVANNAH_LIONS, TORMODS_CRYPT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = option(&resolve_top(&bolt(&s, bear)), P0, 1);
    assert!(vat_exiled(&s, "Bear Cub"));
    let s = bolt(&s, lions);
    // The Lions died; in response to the trigger, exile the graveyard.
    let crypt = s.find_on_battlefield(P0, &TORMODS_CRYPT).unwrap();
    let index = ability_index(&s, crypt, "Exile target player's graveyard");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            crypt,
            index,
            vec![Target::Player(P0)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = resolve_top(&s);
    assert!(s.pending.is_none() || vat_exiled(&s, "Bear Cub"));
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(vat_exiled(&s, "Bear Cub"), "the imprinted card stays");
}

/// Ruling: with no cards in the library, Vexing Arcanix does nothing (no
/// damage).
#[test]
fn vexing_arcanix_does_nothing_to_an_empty_library() {
    let s = Scenario::new()
        .battlefield(P0, &[VEXING_ARCANIX])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let arcanix = s.find_on_battlefield(P0, &VEXING_ARCANIX).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, arcanix, 0)
            .targets(vec![Target::Player(P1)])
            .payment(Payment::from_pool())
            .build(),
    ));
    let s = if s.pending.is_some() {
        name(&s, P1, "Forest")
    } else {
        s
    };
    assert_eq!(s.player(P1).life, 20);
}

/// Sigil of Valor: "Whenever equipped creature attacks alone, it gets +1/+1
/// until end of turn for each other creature you control." The equipped
/// creature needn't be yours: all your creatures are "other" then.
#[test]
fn sigil_of_valor_counts_your_creatures_other_than_the_equipped_one() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &SIGIL_OF_VALOR, P1, &BEAR_CUB)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[cub], P0);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(
        (s.power(cub), s.toughness(cub)),
        (Some(4), Some(4)),
        "+1/+1 for each of the two creatures P0 controls"
    );
}

#[test]
fn sigil_of_valor_doesnt_count_the_equipped_creature_itself() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SAVANNAH_LIONS])
        .attached(P0, &SIGIL_OF_VALOR, P0, &BEAR_CUB)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[cub], P1);
    let s = resolve_top(&s);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
}
