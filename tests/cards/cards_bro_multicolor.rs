//! The Brothers' War (BRO): multicolored cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::cards::{token, token_ids};
use mtg_engine::*;

/// Mishra, Tamer of Mak Fawa: "Each artifact card in your graveyard has
/// unearth {1}{B}{R}." Only artifact cards, only in your graveyard.
#[test]
fn mishra_tamer_of_mak_fawa_grants_unearth_to_your_artifact_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[MISHRA_TAMER_OF_MAK_FAWA])
        .graveyard(P0, &[SOL_RING, GRIZZLY_BEARS])
        .graveyard(P1, &[MIND_STONE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let has_unearth = |s: &GameState, id: ObjectId| {
        s.abilities_of(id)
            .iter()
            .any(|a| matches!(a, Ability::Unearth(_)))
    };
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    assert!(has_unearth(&s, ring));
    assert!(!has_unearth(
        &s,
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap()
    ));
    assert!(!has_unearth(
        &s,
        s.find_in_graveyard(P1, &MIND_STONE).unwrap()
    ));

    let i = ability_index(&s, ring, "Unearth");
    let s = resolve_top(&activate(&s, P0, ring, i, vec![], Payment::from_pool()).unwrap());
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = through_end_step(&s);
    assert!(s.object(ring).is_none());
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_none(), "exiled");
}

/// Mishra, Tamer of Mak Fawa: "Permanents you control have 'Ward—Sacrifice
/// a permanent.'": the opponent targeting one sacrifices one of their own
/// permanents, or the spell is countered.
#[test]
fn mishra_tamer_of_mak_fawa_gives_ward_sacrifice_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[MISHRA_TAMER_OF_MAK_FAWA, GRIZZLY_BEARS])
        .battlefield(P1, &[MOUNTAIN, PLAINS])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::tap(&[mountain]),
    );
    assert_eq!(s.stack.len(), 2, "the ward trigger");
    let s = resolve_top(&s);
    // P1 chooses among their own permanents.
    let paid = choose(&s, P1, vec![plains]);
    assert!(paid.object(plains).is_none());
    let paid = resolve_top(&paid);
    assert!(paid.object(bears).is_none(), "the Bolt resolves");

    let declined = choose(&s, P1, vec![]);
    assert!(declined.stack.is_empty(), "countered");
    assert!(declined.object(bears).is_some());
}

// ----- Mishra, Claimed by Gix ----------------------------------------------

#[test]
fn mishra_claimed_by_gix_drains_for_each_attacking_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MISHRA_CLAIMED_BY_GIX, BEAR_CUB])
        .build();
    let mishra = s.find_on_battlefield(P0, &MISHRA_CLAIMED_BY_GIX).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[mishra, bear], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
    // Without a Phyrexian Dragon Engine attacking, nothing melds.
    assert!(s.find_on_battlefield(P0, &MISHRA_CLAIMED_BY_GIX).is_some());
}

#[test]
fn mishra_claimed_by_gix_melds_with_an_attacking_dragon_engine() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MISHRA_CLAIMED_BY_GIX, PHYREXIAN_DRAGON_ENGINE])
        .hand(P1, &[FOREST, FOREST, FOREST])
        .build();
    let mishra = s.find_on_battlefield(P0, &MISHRA_CLAIMED_BY_GIX).unwrap();
    let engine = s.find_on_battlefield(P0, &PHYREXIAN_DRAGON_ENGINE).unwrap();
    let s = attack(&s, P0, &[mishra, engine], P1);
    let s = resolve_top(&s);
    // Drained for two attackers, then melded: tapped and attacking.
    assert_eq!(s.player(P1).life, 18);
    let lost = s.find_on_battlefield(P0, &MISHRA_LOST_TO_PHYREXIA).unwrap();
    let o = s.object(lost).unwrap();
    assert!(o.tapped);
    assert_eq!(o.attacking, Some(AttackTarget::Player(P1)));
    assert_eq!(o.melded.len(), 2);
    // Rule 713.5c: 4 + 3.
    assert_eq!(s.characteristics(lost).unwrap().mana_value(), 7);
    // Its enters trigger: choose three modes.
    assert!(
        matches!(s.pending, Some(Decision::TriggerMode { .. })),
        "{:?}",
        s.pending
    );
}

#[test]
fn mishra_claimed_by_gix_melds_only_if_both_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MISHRA_CLAIMED_BY_GIX, PHYREXIAN_DRAGON_ENGINE])
        .build();
    let mishra = s.find_on_battlefield(P0, &MISHRA_CLAIMED_BY_GIX).unwrap();
    let s = attack(&s, P0, &[mishra], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_on_battlefield(P0, &MISHRA_CLAIMED_BY_GIX).is_some());
    assert!(
        s.find_on_battlefield(P0, &PHYREXIAN_DRAGON_ENGINE)
            .is_some()
    );
}

// ----- Mishra, Lost to Phyrexia --------------------------------------------

/// Mishra attacks P1, its trigger's modes `modes` chosen.
fn mishra_lost_attacks(sc: Scenario, modes: [usize; 3]) -> GameState {
    let s = sc
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MISHRA_LOST_TO_PHYREXIA])
        .build();
    let mishra = s.find_on_battlefield(P0, &MISHRA_LOST_TO_PHYREXIA).unwrap();
    let mut s = attack(&s, P0, &[mishra], P1);
    for mode in modes {
        let Some(Decision::TriggerMode { available, .. }) = &s.pending else {
            panic!("expected a mode choice, got {:?}", s.pending);
        };
        assert!(available.contains(&mode));
        s = option(&s, P0, mode);
    }
    s
}

#[test]
fn mishra_lost_to_phyrexia_grants_evasion_shrinks_their_creatures_and_makes_powerstones() {
    let sc = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB]);
    let s = mishra_lost_attacks(sc, [3, 4, 5]);
    let s = resolve_top(&s);
    let mishra = s.find_on_battlefield(P0, &MISHRA_LOST_TO_PHYREXIA).unwrap();
    let ours = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    for id in [mishra, ours] {
        assert!(s.has_keyword(id, Keyword::Menace));
        assert!(s.has_keyword(id, Keyword::Trample));
    }
    assert!(!s.has_keyword(theirs, Keyword::Menace));
    assert_eq!(s.power(theirs), Some(1));
    assert_eq!(s.power(ours), Some(2));
    let stones: Vec<&GameObject> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&token_ids::POWERSTONE))
        .collect();
    assert_eq!(stones.len(), 2);
    assert!(stones.iter().all(|o| o.tapped && o.controller == P0));
}

#[test]
fn mishra_lost_to_phyrexia_makes_an_opponent_discard_deals_damage_and_destroys_an_artifact() {
    let sc = Scenario::new()
        .permanent(P1, token(&token_ids::POWERSTONE).unwrap())
        .hand(P1, &[FOREST, FOREST]);
    let s = mishra_lost_attacks(sc, [0, 1, 2]);
    let stone = s
        .permanents()
        .find(|o| o.controller == P1)
        .map(|o| o.id)
        .unwrap();
    let s = choose_targets(
        &s,
        P0,
        vec![
            Target::Player(P1),
            Target::Player(P1),
            Target::Object(stone),
        ],
    );
    let s = resolve_top(&s);
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(s.player(P1).life, 17);
    assert!(s.object(stone).is_none());
}

// ----- Urza, Lord Protector ------------------------------------------------

#[test]
fn urza_lord_protector_makes_artifact_instant_and_sorcery_spells_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[URZA_LORD_PROTECTOR])
        .hand(P0, &[THE_MIGHTSTONE_AND_WEAKSTONE, MURDER, BEAR_CUB])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    // {5} for {4}.
    let s = cast(
        &s,
        P0,
        &THE_MIGHTSTONE_AND_WEAKSTONE,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &THE_MIGHTSTONE_AND_WEAKSTONE)
            .is_some()
    );
    // A creature spell costs what it costs: {1}{G} takes both green.
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 0);
    // {1}{B}{B} for {B}{B}.
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

#[test]
fn urza_lord_protector_melds_with_the_mightstone_and_weakstone() {
    let s = Scenario::new()
        .battlefield(P0, &[URZA_LORD_PROTECTOR, THE_MIGHTSTONE_AND_WEAKSTONE])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let urza = s.find_on_battlefield(P0, &URZA_LORD_PROTECTOR).unwrap();
    let index = ability_index(&s, urza, "{7}:");
    let s = activate(&s, P0, urza, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let planeswalker = s.find_on_battlefield(P0, &URZA_PLANESWALKER).unwrap();
    // Rule 306.5b: it enters with its printed loyalty.
    assert_eq!(
        s.object(planeswalker)
            .unwrap()
            .counter(&CounterKind::Loyalty),
        7
    );
    // Rule 713.5c: mana value 3 + 5.
    assert_eq!(s.characteristics(planeswalker).unwrap().mana_value(), 8);
    assert_eq!(s.find_on_battlefield(P0, &URZA_LORD_PROTECTOR), None);
    assert_eq!(
        s.find_on_battlefield(P0, &THE_MIGHTSTONE_AND_WEAKSTONE),
        None
    );
}

#[test]
fn urza_lord_protector_does_nothing_without_the_stones() {
    let s = Scenario::new()
        .battlefield(P0, &[URZA_LORD_PROTECTOR])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let urza = s.find_on_battlefield(P0, &URZA_LORD_PROTECTOR).unwrap();
    let index = ability_index(&s, urza, "{7}:");
    let s = activate(&s, P0, urza, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &URZA_LORD_PROTECTOR).is_some());
    assert!(s.exile.is_empty());
}

#[test]
fn urza_lord_protector_melds_only_at_sorcery_speed() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[URZA_LORD_PROTECTOR, THE_MIGHTSTONE_AND_WEAKSTONE])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let urza = s.find_on_battlefield(P0, &URZA_LORD_PROTECTOR).unwrap();
    let index = ability_index(&s, urza, "{7}:");
    assert!(activate(&s, P0, urza, index, vec![], Payment::from_pool()).is_err());
}

// ----- Urza, Planeswalker --------------------------------------------------

fn urza_planeswalker(sc: Scenario) -> (GameState, ObjectId) {
    let s = sc.battlefield(P0, &[URZA_PLANESWALKER]).build();
    let urza = s.find_on_battlefield(P0, &URZA_PLANESWALKER).unwrap();
    (s, urza)
}

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

#[test]
fn urza_planeswalker_activates_loyalty_abilities_twice_each_turn() {
    let (s, urza) = urza_planeswalker(Scenario::new().library(P0, &[FOREST, FOREST, FOREST]));
    assert_eq!(loyalty(&s, urza), 7);
    // +1: draw two, then discard a card.
    let plus_one = ability_index(&s, urza, "+1:");
    let s = activate(&s, P0, urza, plus_one, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    // 0: two 1/1 colorless Soldier artifact creature tokens.
    let zero = ability_index(&s, urza, "0: Create");
    let s = activate(&s, P0, urza, zero, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let soldiers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&token_ids::SOLDIER_1_1_COLORLESS))
        .map(|o| o.id)
        .collect();
    assert_eq!(soldiers.len(), 2);
    let soldier = s.characteristics(soldiers[0]).unwrap();
    assert!(soldier.has_type(CardType::Artifact) && soldier.has_type(CardType::Creature));
    assert_eq!(loyalty(&s, urza), 8);
    // Rule 606.3: twice, not three times.
    assert!(activate(&s, P0, urza, plus_one, vec![], Payment::default()).is_err());
}

#[test]
fn urza_planeswalker_plus_two_reduces_costs_this_turn_and_gains_life() {
    let (s, urza) = urza_planeswalker(
        Scenario::new()
            .hand(P0, &[MURDER])
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Black, 2),
    );
    let plus_two = ability_index(&s, urza, "+2:");
    let s = activate(&s, P0, urza, plus_two, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(loyalty(&s, urza), 9);
    // Murder for {B}{B}: the {1} is reduced away (it can't go below that).
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.object(bear).is_none());
}

#[test]
fn urza_planeswalker_minus_three_exiles_a_nonland_permanent() {
    let (s, urza) = urza_planeswalker(Scenario::new().battlefield(P1, &[BEAR_CUB]));
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let minus_three = ability_index(&s, urza, "−3:");
    let s = activate(
        &s,
        P0,
        urza,
        minus_three,
        vec![Target::Object(bear)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 1);
    assert_eq!(loyalty(&s, urza), 4);
}

#[test]
fn urza_planeswalker_minus_ten_spares_artifacts_and_planeswalkers_you_control() {
    let (s, urza) = urza_planeswalker(
        Scenario::new()
            .counters(P0, &URZA_PLANESWALKER, CounterKind::Loyalty, 4)
            .battlefield(P0, &[BEAR_CUB, FOREST])
            .permanent(P0, token(&token_ids::POWERSTONE).unwrap())
            .battlefield(P1, &[BEAR_CUB]),
    );
    let minus_ten = ability_index(&s, urza, "−10:");
    let s = activate(&s, P0, urza, minus_ten, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    // The Powerstone survives; Urza survives the destruction (but has 1
    // loyalty left); every other nonland permanent is destroyed.
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(
        s.permanents()
            .any(|o| o.card.oracle_id.as_ref() == Some(&token_ids::POWERSTONE))
    );
    assert_eq!(loyalty(&s, urza), 1);
}

// ----- Shared helpers ------------------------------------------------------

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn pool() -> Payment {
    Payment::from_pool()
}

fn powerstones(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == "Powerstone Token")
        .map(|o| o.id)
        .collect()
}

fn soldier_token() -> CardDefinition {
    token(&token_ids::SOLDIER_1_1_COLORLESS).unwrap()
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

// ----- Arbalest Engineers --------------------------------------------------

fn arbalest_engineers_enters(sc: Scenario) -> GameState {
    let s = sc
        .hand(P0, &[ARBALEST_ENGINEERS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    resolve_top(&cast(&s, P0, &ARBALEST_ENGINEERS, vec![], pool()))
}

#[test]
fn arbalest_engineers_deals_1_damage_to_any_target() {
    let s = arbalest_engineers_enters(Scenario::new());
    let s = option(&s, P0, 0);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn arbalest_engineers_puts_a_counter_and_gives_trample_and_haste() {
    let s = arbalest_engineers_enters(Scenario::new().battlefield(P1, &[BEAR_CUB]));
    let bear = on_bf(&s, P1, &BEAR_CUB);
    let s = option(&s, P0, 1);
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(s.has_keyword(bear, Keyword::Haste));
}

#[test]
fn arbalest_engineers_makes_a_tapped_powerstone() {
    let s = arbalest_engineers_enters(Scenario::new());
    let s = option(&s, P0, 2);
    let s = resolve_top(&s);
    let stones = powerstones(&s, P0);
    assert_eq!(stones.len(), 1);
    assert!(s.object(stones[0]).unwrap().tapped);
}

// ----- Battery Bearer ------------------------------------------------------

#[test]
fn battery_bearer_creatures_tap_for_mana_that_only_pays_artifact_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTERY_BEARER, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BEAR_CUB, SOL_RING])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    assert!(
        s.abilities_of(bear)
            .iter()
            .any(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
    );
    // Opponents' creatures don't get it.
    let theirs = on_bf(&s, P1, &BEAR_CUB);
    assert!(
        !s.abilities_of(theirs)
            .iter()
            .any(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
    );
    let index = s
        .abilities_of(bear)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s =
        activate_for_mana(&s, P0, bear, index, Payment::default(), ManaType::Colorless).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
    // Bear Cub's {1} could only be paid with that {C}.
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], pool()).is_err());
    // Sol Ring ({1}) is an artifact spell.
    let s = cast(&s, P0, &SOL_RING, vec![], pool());
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn battery_bearer_draws_for_an_artifact_spell_with_mana_value_6_or_more() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTERY_BEARER])
        .hand(P0, &[ARTIFICERS_DRAGON, THE_MIGHTSTONE_AND_WEAKSTONE])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Colorless, 11)
        .build();
    // Mana value 5: no trigger.
    let s = cast(&s, P0, &THE_MIGHTSTONE_AND_WEAKSTONE, vec![], pool());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = resolve_top(&option(&s, P0, 0));
    let before = s.player(P0).hand.len();
    // Mana value 6: the trigger is above the spell.
    let s = cast(&s, P0, &ARTIFICERS_DRAGON, vec![], pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    // The dragon left the hand (cast) and a card was drawn.
    assert_eq!(s.player(P0).hand.len(), before);
}

// ----- Deathbloom Ritualist ------------------------------------------------

#[test]
fn deathbloom_ritualist_adds_mana_for_each_creature_card_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHBLOOM_RITUALIST])
        .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS, FOREST, SOL_RING])
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let ritualist = on_bf(&s, P0, &DEATHBLOOM_RITUALIST);
    let s = activate_for_mana(&s, P0, ritualist, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

#[test]
fn deathbloom_ritualist_adds_nothing_with_no_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHBLOOM_RITUALIST])
        .graveyard(P0, &[FOREST])
        .build();
    let ritualist = on_bf(&s, P0, &DEATHBLOOM_RITUALIST);
    let s = activate_for_mana(&s, P0, ritualist, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

// ----- Evangel of Synthesis ------------------------------------------------

#[test]
fn evangel_of_synthesis_loots_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[EVANGEL_OF_SYNTHESIS, FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &EVANGEL_OF_SYNTHESIS,
        vec![],
        pool(),
    )));
    // Discard the Forest, keeping the Island drawn.
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    // One card drawn: still 2/3 without menace.
    let evangel = on_bf(&s, P0, &EVANGEL_OF_SYNTHESIS);
    assert_eq!(s.power(evangel), Some(2));
    assert!(!s.has_keyword(evangel, Keyword::Menace));
}

#[test]
fn evangel_of_synthesis_gets_plus_one_and_menace_after_two_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[EVANGEL_OF_SYNTHESIS])
        .hand(P0, &[TOLARIAN_WINDS, FOREST, FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let evangel = on_bf(&s, P0, &EVANGEL_OF_SYNTHESIS);
    assert_eq!(s.power(evangel), Some(2));
    assert!(!s.has_keyword(evangel, Keyword::Menace));
    let s = resolve_top(&cast(&s, P0, &TOLARIAN_WINDS, vec![], pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.power(evangel), Some(3));
    assert!(s.has_keyword(evangel, Keyword::Menace));
}

// ----- Fallaji Vanguard ----------------------------------------------------

#[test]
fn fallaji_vanguard_pumps_a_target_when_it_or_another_creature_enters() {
    let s = Scenario::new()
        .hand(P0, &[FALLAJI_VANGUARD])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let theirs = on_bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &FALLAJI_VANGUARD, vec![], pool()));
    // "This creature or another": its own entering triggers it.
    let s = choose_targets(&s, P0, vec![obj(theirs)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(theirs), Some(4));
}

#[test]
fn fallaji_vanguard_triggers_for_another_creature_you_control_only() {
    let s = Scenario::new()
        .battlefield(P0, &[FALLAJI_VANGUARD])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let vanguard = on_bf(&s, P0, &FALLAJI_VANGUARD);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], pool()));
    let s = choose_targets(&s, P0, vec![obj(vanguard)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(vanguard), Some(4));
    // An opponent's creature entering doesn't.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FALLAJI_VANGUARD])
        .hand(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P1, &BEAR_CUB, vec![], pool()));
    assert!(s.stack.is_empty() && s.pending.is_none());
}

// ----- Hajar, Loyal Bodyguard ----------------------------------------------

#[test]
fn hajar_sacrifices_to_pump_and_protect_legendary_creatures_you_control() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[HAJAR_LOYAL_BODYGUARD, HARBIN_VANGUARD_AVIATOR, BEAR_CUB],
        )
        .battlefield(P1, &[URZA_PRINCE_OF_KROOG])
        .build();
    let hajar = on_bf(&s, P0, &HAJAR_LOYAL_BODYGUARD);
    let harbin = on_bf(&s, P0, &HARBIN_VANGUARD_AVIATOR);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let urza = on_bf(&s, P1, &URZA_PRINCE_OF_KROOG);
    let index = ability_index(&s, hajar, "Sacrifice Hajar");
    let s = activate(&s, P0, hajar, index, vec![], pool()).unwrap();
    assert!(s.object(hajar).is_none(), "sacrificed as a cost");
    let s = resolve_top(&s);
    assert_eq!(s.power(harbin), Some(4));
    assert!(s.has_keyword(harbin, Keyword::Indestructible));
    assert_eq!(s.power(bear), Some(2));
    assert!(!s.has_keyword(bear, Keyword::Indestructible));
    assert_eq!(s.power(urza), Some(2));
    assert!(!s.has_keyword(urza, Keyword::Indestructible));
}

// ----- Harbin, Vanguard Aviator --------------------------------------------

#[test]
fn harbin_boosts_the_team_when_five_soldiers_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                HARBIN_VANGUARD_AVIATOR,
                YOTIAN_SOLDIER,
                YOTIAN_SOLDIER,
                YOTIAN_SOLDIER,
                YOTIAN_SOLDIER,
                BEAR_CUB,
            ],
        )
        .build();
    let harbin = on_bf(&s, P0, &HARBIN_VANGUARD_AVIATOR);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let soldiers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Yotian Soldier")
        .map(|o| o.id)
        .collect();
    let mut attackers = soldiers.clone();
    attackers.push(harbin);
    let s = attack(&s, P0, &attackers, P1);
    let s = resolve_top(&s);
    assert_eq!(s.power(harbin), Some(4));
    assert!(s.has_keyword(soldiers[0], Keyword::Flying));
    // Every creature you control, attacking or not.
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

#[test]
fn harbin_does_nothing_with_only_four_soldiers_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                HARBIN_VANGUARD_AVIATOR,
                YOTIAN_SOLDIER,
                YOTIAN_SOLDIER,
                YOTIAN_SOLDIER,
                BEAR_CUB,
            ],
        )
        .build();
    let harbin = on_bf(&s, P0, &HARBIN_VANGUARD_AVIATOR);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let mut attackers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Yotian Soldier")
        .map(|o| o.id)
        .collect();
    attackers.push(harbin);
    attackers.push(bear);
    let s = attack(&s, P0, &attackers, P1);
    assert!(s.stack.is_empty(), "five attackers but only four Soldiers");
}

// ----- Hero of the Dunes ---------------------------------------------------

#[test]
fn hero_of_the_dunes_returns_a_cheap_artifact_or_creature_and_pumps_cheap_creatures() {
    let s = Scenario::new()
        .hand(P0, &[HERO_OF_THE_DUNES])
        .graveyard(P0, &[SOL_RING, GRIZZLY_BEARS, SERRA_ANGEL])
        .graveyard(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &HERO_OF_THE_DUNES, vec![], pool()));
    // Mana value 5 and the opponent's graveyard are out.
    for bad in [angel, theirs] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(bad)],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    let s = resolve_top(&s);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.power(bears), Some(3), "mana value 2: +1/+0");
    let hero = on_bf(&s, P0, &HERO_OF_THE_DUNES);
    assert_eq!(s.power(hero), Some(3), "mana value 5: no bonus");
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    let _ = ring;
}

#[test]
fn hero_of_the_dunes_can_return_a_cheap_artifact() {
    let s = Scenario::new()
        .hand(P0, &[HERO_OF_THE_DUNES])
        .graveyard(P0, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let s = resolve_top(&cast(&s, P0, &HERO_OF_THE_DUNES, vec![], pool()));
    let s = choose_targets(&s, P0, vec![obj(ring)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

// ----- Junkyard Genius -----------------------------------------------------

#[test]
fn junkyard_genius_makes_a_tapped_powerstone() {
    let s = Scenario::new()
        .hand(P0, &[JUNKYARD_GENIUS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &JUNKYARD_GENIUS,
        vec![],
        pool(),
    )));
    let stones = powerstones(&s, P0);
    assert_eq!(stones.len(), 1);
    assert!(s.object(stones[0]).unwrap().tapped);
}

#[test]
fn junkyard_genius_sacrifices_another_creature_or_artifact_to_pump_the_others() {
    let s = Scenario::new()
        .battlefield(P0, &[JUNKYARD_GENIUS, BEAR_CUB, SOL_RING])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let genius = on_bf(&s, P0, &JUNKYARD_GENIUS);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let ring = on_bf(&s, P0, &SOL_RING);
    let index = ability_index(&s, genius, "Sacrifice another");
    // Not itself.
    let itself = Payment {
        additional: vec![AdditionalCost::Sacrifice(genius)],
        ..pool()
    };
    assert!(activate(&s, P0, genius, index, vec![], itself).is_err());
    let pay_ring = Payment {
        additional: vec![AdditionalCost::Sacrifice(ring)],
        ..pool()
    };
    let s = activate(&s, P0, genius, index, vec![], pay_ring).unwrap();
    assert!(s.object(ring).is_none());
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Menace));
    assert!(s.has_keyword(bear, Keyword::Haste));
    // Not Junkyard Genius itself.
    assert_eq!(s.power(genius), Some(2));
    assert!(!s.has_keyword(genius, Keyword::Menace));
}

// ----- Legions to Ashes ----------------------------------------------------

#[test]
fn legions_to_ashes_exiles_the_permanent_and_its_namesake_tokens() {
    let s = Scenario::new()
        .hand(P0, &[LEGIONS_TO_ASHES])
        .permanent(P1, soldier_token())
        .permanent(P1, soldier_token())
        .permanent(P1, soldier_token())
        .permanent(P0, soldier_token())
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let theirs: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.name == "Soldier Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(theirs.len(), 3);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEGIONS_TO_ASHES,
        vec![obj(theirs[0])],
        pool(),
    ));
    assert!(
        theirs.iter().all(|id| s.object(*id).is_none()),
        "all three tokens"
    );
    // Your own Soldier token and their other permanents stay.
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Soldier Token" && o.controller == P0)
            .count(),
        1
    );
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn legions_to_ashes_exiles_a_nontoken_permanent_and_spares_other_tokens() {
    let s = Scenario::new()
        .hand(P0, &[LEGIONS_TO_ASHES])
        .permanent(P1, soldier_token())
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bear = on_bf(&s, P1, &BEAR_CUB);
    // Lands and your own permanents aren't legal targets.
    for bad in [on_bf(&s, P1, &FOREST), on_bf(&s, P0, &GRIZZLY_BEARS)] {
        assert!(try_cast(&s, P0, &LEGIONS_TO_ASHES, vec![obj(bad)], pool()).is_err());
    }
    let s = resolve_top(&cast(&s, P0, &LEGIONS_TO_ASHES, vec![obj(bear)], pool()));
    assert!(s.object(bear).is_none());
    assert_eq!(s.exile.len(), 1);
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Soldier Token" && o.controller == P1)
            .count(),
        1
    );
}

// ----- Queen Kayla bin-Kroog -----------------------------------------------

#[test]
fn queen_kayla_discards_the_hand_draws_that_many_and_returns_one_of_each_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[QUEEN_KAYLA_BIN_KROOG])
        .hand(
            P0,
            &[SOL_RING, GRIZZLY_BEARS, BEAR_CUB, SERRA_ANGEL, FOREST],
        )
        .graveyard(P0, &[MIND_STONE])
        .unknown_library(P0, 8)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let kayla = on_bf(&s, P0, &QUEEN_KAYLA_BIN_KROOG);
    let mind_stone = s.find_in_graveyard(P0, &MIND_STONE).unwrap();
    let index = ability_index(&s, kayla, "Discard all");
    let s = activate(&s, P0, kayla, index, vec![], pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 5, "drew that many");
    assert_eq!(s.player(P0).graveyard.len(), 6);
    // Mana value 1: the Sol Ring.
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let s = choose(&s, P0, vec![ring]);
    // Mana value 2: two discarded candidates (Mind Stone was already there).
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![mind_stone]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not discarded this way"
    );
    let s = choose(&s, P0, vec![bears]);
    // Mana value 3: none, so nothing is asked.
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// Queen Kayla with Rest in Peace out (ruling; rule 400.7j): the
/// discarded cards were exiled instead, and are chosen and returned from
/// exile.
#[test]
fn queen_kayla_finds_the_discarded_cards_in_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[QUEEN_KAYLA_BIN_KROOG, REST_IN_PEACE])
        .hand(P0, &[SOL_RING, FOREST])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let kayla = on_bf(&s, P0, &QUEEN_KAYLA_BIN_KROOG);
    let index = ability_index(&s, kayla, "Discard all");
    let s = resolve_top(&activate(&s, P0, kayla, index, vec![], pool()).unwrap());
    assert!(s.player(P0).graveyard.is_empty(), "exiled instead");
    let ring = exiled(&s, &SOL_RING);
    let s = choose(&s, P0, vec![ring]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

#[test]
fn queen_kayla_may_return_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[QUEEN_KAYLA_BIN_KROOG])
        .hand(P0, &[SOL_RING])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let kayla = on_bf(&s, P0, &QUEEN_KAYLA_BIN_KROOG);
    let index = ability_index(&s, kayla, "Discard all");
    let s = activate(&s, P0, kayla, index, vec![], pool()).unwrap();
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn queen_kayla_activates_only_as_a_sorcery() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[QUEEN_KAYLA_BIN_KROOG])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let kayla = on_bf(&s, P0, &QUEEN_KAYLA_BIN_KROOG);
    let index = ability_index(&s, kayla, "Discard all");
    assert!(activate(&s, P0, kayla, index, vec![], pool()).is_err());
}

// ----- Saheeli, Filigree Master --------------------------------------------

#[test]
fn saheeli_scries_and_may_tap_an_artifact_to_draw() {
    let sc = || {
        Scenario::new()
            .battlefield(P0, &[SAHEELI_FILIGREE_MASTER, SOL_RING])
            .library(P0, &[FOREST, ISLAND, ISLAND])
    };
    let s = sc().build();
    let saheeli = on_bf(&s, P0, &SAHEELI_FILIGREE_MASTER);
    let ring = on_bf(&s, P0, &SOL_RING);
    let index = ability_index(&s, saheeli, "+1:");
    let s2 = activate(&s, P0, saheeli, index, vec![], Payment::default()).unwrap();
    let s2 = keep_all(&resolve_top(&s2));
    let s2 = option(&s2, P0, 1);
    let s2 = if matches!(s2.pending, Some(Decision::EffectChoice { .. })) {
        choose(&s2, P0, vec![ring])
    } else {
        s2
    };
    assert!(s2.object(ring).unwrap().tapped);
    assert_eq!(s2.player(P0).hand.len(), 1);
    // Declining taps nothing and draws nothing.
    let s3 = activate(&s, P0, saheeli, index, vec![], Payment::default()).unwrap();
    let s3 = keep_all(&resolve_top(&s3));
    let s3 = option(&s3, P0, 0);
    assert!(!s3.object(ring).unwrap().tapped);
    assert!(s3.player(P0).hand.is_empty());
    // With no untapped artifact, nothing is asked and nothing is drawn.
    let s4 = Scenario::new()
        .battlefield(P0, &[SAHEELI_FILIGREE_MASTER])
        .battlefield_tapped(P0, &[SOL_RING])
        .library(P0, &[FOREST, ISLAND, ISLAND])
        .build();
    let saheeli4 = on_bf(&s4, P0, &SAHEELI_FILIGREE_MASTER);
    let s4 = activate(&s4, P0, saheeli4, index, vec![], Payment::default()).unwrap();
    let s4 = keep_all(&resolve_top(&s4));
    assert!(s4.pending.is_none(), "{:?}", s4.pending);
    assert!(s4.player(P0).hand.is_empty());
}

#[test]
fn saheeli_makes_two_hasty_thopters() {
    let s = Scenario::new()
        .battlefield(P0, &[SAHEELI_FILIGREE_MASTER])
        .build();
    let saheeli = on_bf(&s, P0, &SAHEELI_FILIGREE_MASTER);
    let index = ability_index(&s, saheeli, "−2:");
    let s = activate(&s, P0, saheeli, index, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let thopters: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Thopter Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(thopters.len(), 2);
    for t in thopters {
        assert!(s.has_keyword(t, Keyword::Flying));
        assert!(s.has_keyword(t, Keyword::Haste));
        assert_eq!(s.power(t), Some(1));
    }
}

#[test]
fn saheeli_emblem_pumps_artifact_creatures_and_cheapens_artifact_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SAHEELI_FILIGREE_MASTER, YOTIAN_SOLDIER, BEAR_CUB])
        .battlefield(P1, &[YOTIAN_SOLDIER])
        .counters(P0, &SAHEELI_FILIGREE_MASTER, CounterKind::Loyalty, 2)
        .hand(P0, &[MIND_STONE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let saheeli = on_bf(&s, P0, &SAHEELI_FILIGREE_MASTER);
    let soldier = on_bf(&s, P0, &YOTIAN_SOLDIER);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let theirs = on_bf(&s, P1, &YOTIAN_SOLDIER);
    let (p, t) = (s.power(soldier).unwrap(), s.toughness(soldier).unwrap());
    assert!(try_cast(&s, P0, &MIND_STONE, vec![], pool()).is_err());
    let index = ability_index(&s, saheeli, "−4:");
    let s = activate(&s, P0, saheeli, index, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(soldier), Some(p + 1));
    assert_eq!(s.toughness(soldier), Some(t + 1));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(theirs), Some(p));
    // Mind Stone ({2}) costs {1}.
    let s = cast(&s, P0, &MIND_STONE, vec![], pool());
    assert_eq!(s.stack.len(), 1);
}

// ----- Sarinth Greatwurm ---------------------------------------------------

#[test]
fn sarinth_greatwurm_makes_a_tapped_powerstone_whenever_any_land_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[SARINTH_GREATWURM])
        .hand(P0, &[FOREST])
        .build();
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    let stones = powerstones(&s, P0);
    assert_eq!(stones.len(), 1);
    assert!(s.object(stones[0]).unwrap().tapped);
    // An opponent's land too, and you get the Powerstone.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SARINTH_GREATWURM])
        .hand(P1, &[FOREST])
        .build();
    let s = play_land(&s, P1, &FOREST);
    let s = resolve_top(&s);
    assert_eq!(powerstones(&s, P0).len(), 1);
    assert!(powerstones(&s, P1).is_empty());
}

#[test]
fn sarinth_greatwurm_ignores_a_nonland_permanent_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[SARINTH_GREATWURM])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], pool()));
    assert!(s.stack.is_empty());
    assert!(powerstones(&s, P0).is_empty());
}

// ----- Skyfisher Spider ----------------------------------------------------

fn skyfisher_spider_enters(sc: Scenario) -> GameState {
    let s = sc
        .hand(P0, &[SKYFISHER_SPIDER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    // The spell, then its enters trigger.
    resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SKYFISHER_SPIDER,
        vec![],
        pool(),
    )))
}

#[test]
fn skyfisher_spider_sacrifices_a_creature_to_destroy_a_nonland_permanent() {
    let s = skyfisher_spider_enters(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS, FOREST]),
    );
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let theirs = on_bf(&s, P1, &GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![bear]);
    assert!(s.object(bear).is_none());
    let s = choose_targets(&s, P0, vec![obj(theirs)]);
    let s = resolve_top(&s);
    assert!(s.object(theirs).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

#[test]
fn skyfisher_spider_may_decline_to_sacrifice() {
    let s = skyfisher_spider_enters(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS]),
    );
    let s = choose(&s, P0, vec![]);
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn skyfisher_spider_with_no_other_creature_does_nothing() {
    let s = skyfisher_spider_enters(Scenario::new().battlefield(P1, &[GRIZZLY_BEARS]));
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn skyfisher_spider_dying_may_gain_life_for_each_creature_card_and_exile_itself() {
    let sc = || {
        Scenario::new()
            .battlefield(P0, &[SKYFISHER_SPIDER])
            .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS, FOREST])
            .graveyard(P1, &[BEAR_CUB])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = sc();
    let spider = on_bf(&s, P0, &SKYFISHER_SPIDER);
    let bolt =
        |s: &GameState| resolve_top(&cast(s, P0, &LIGHTNING_BOLT, vec![obj(spider)], pool()));
    // Yes: two creature cards plus the Spider itself.
    let yes = option(&resolve_top(&bolt(&s)), P0, 1);
    assert_eq!(yes.player(P0).life, 23);
    assert!(yes.find_in_graveyard(P0, &SKYFISHER_SPIDER).is_none());
    assert!(yes.exile.iter().any(|id| {
        yes.object(*id)
            .is_some_and(|o| o.card.name == "Skyfisher Spider")
    }));
    // No: the Spider stays in the graveyard.
    let no = option(&resolve_top(&bolt(&s)), P0, 0);
    assert_eq!(no.player(P0).life, 20);
    assert!(no.find_in_graveyard(P0, &SKYFISHER_SPIDER).is_some());
}

// ----- Tawnos, the Toymaker ------------------------------------------------

fn tawnos_casts(card: OracleId, mana: ManaType) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[TAWNOS_THE_TOYMAKER])
        .hand(P0, std::slice::from_ref(&card))
        .mana(P0, mana, 2)
        .build();
    cast(&s, P0, &card, vec![], pool())
}

#[test]
fn tawnos_copies_a_beast_creature_spell_as_an_artifact_token() {
    let s = tawnos_casts(GARRUKS_COMPANION, ManaType::Green);
    assert_eq!(s.stack.len(), 2);
    let s = option(&resolve_top(&s), P0, 1);
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let beasts: Vec<&GameObject> = s
        .permanents()
        .filter(|o| o.card.name == "Garruk's Companion")
        .collect();
    assert_eq!(beasts.len(), 2);
    let copy = beasts.iter().find(|o| o.card.is_token).unwrap();
    let c = s.characteristics(copy.id).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    let original = beasts.iter().find(|o| !o.card.is_token).unwrap();
    let c = s.characteristics(original.id).unwrap();
    assert!(!c.has_type(CardType::Artifact));
}

#[test]
fn tawnos_may_decline_to_copy() {
    let s = tawnos_casts(GARRUKS_COMPANION, ManaType::Green);
    let s = option(&resolve_top(&s), P0, 0);
    let s = resolve_top(&s);
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Garruk's Companion")
            .count(),
        1
    );
}

#[test]
fn tawnos_triggers_for_a_bird_but_not_for_other_creatures() {
    let s = tawnos_casts(BIRDS_OF_PARADISE, ManaType::Green);
    assert_eq!(s.stack.len(), 2, "a Bird spell");
    let s = tawnos_casts(BEAR_CUB, ManaType::Green);
    assert_eq!(s.stack.len(), 1, "a Bear spell");
}

// ----- Third Path Iconoclast -----------------------------------------------

#[test]
fn third_path_iconoclast_makes_a_soldier_for_each_noncreature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[THIRD_PATH_ICONOCLAST])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    // A creature spell doesn't trigger it.
    let s = cast(&s, P0, &BEAR_CUB, vec![], pool());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let soldiers: Vec<&GameObject> = s
        .permanents()
        .filter(|o| o.card.name == "Soldier Token" && o.controller == P0)
        .collect();
    assert_eq!(soldiers.len(), 1);
    let c = s.characteristics(soldiers[0].id).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert!(c.colors.is_empty());
}

// ----- Tocasia, Dig Site Mentor --------------------------------------------

#[test]
fn tocasia_gives_creatures_vigilance_and_a_surveil_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[TOCASIA_DIG_SITE_MENTOR, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let theirs = on_bf(&s, P1, &BEAR_CUB);
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert!(!s.has_keyword(theirs, Keyword::Vigilance));
    let index = ability_index(&s, bear, "Surveil 1");
    let s = activate(&s, P0, bear, index, vec![], Payment::default()).unwrap();
    assert!(s.object(bear).unwrap().tapped);
    let s = resolve_top(&s);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    // Opponents' creatures can't.
    assert!(
        s.abilities_of(theirs)
            .iter()
            .all(|a| !matches!(a, Ability::Activated(_)))
    );
}

#[test]
fn tocasia_returns_artifacts_with_total_mana_value_10_or_less_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(
            P0,
            &[
                TOCASIA_DIG_SITE_MENTOR,
                SOL_RING,
                MIND_STONE,
                THE_MIGHTSTONE_AND_WEAKSTONE,
                ARTIFICERS_DRAGON,
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let tocasia = s.find_in_graveyard(P0, &TOCASIA_DIG_SITE_MENTOR).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let stone = s.find_in_graveyard(P0, &MIND_STONE).unwrap();
    let mightstone = s
        .find_in_graveyard(P0, &THE_MIGHTSTONE_AND_WEAKSTONE)
        .unwrap();
    let dragon = s.find_in_graveyard(P0, &ARTIFICERS_DRAGON).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, tocasia, "Return any number");
    // 5 + 6 = 11 is too much, and a creature that isn't an artifact is out.
    for bad in [vec![mightstone, dragon], vec![bears]] {
        assert!(
            activate(
                &s,
                P0,
                tocasia,
                index,
                bad.into_iter().map(obj).collect(),
                pool()
            )
            .is_err()
        );
    }
    let s = activate(
        &s,
        P0,
        tocasia,
        index,
        vec![obj(ring), obj(stone), obj(mightstone)],
        pool(),
    )
    .unwrap();
    assert!(
        s.find_in_graveyard(P0, &TOCASIA_DIG_SITE_MENTOR).is_none(),
        "exiled as a cost"
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P0, &MIND_STONE).is_some());
    assert!(
        s.find_on_battlefield(P0, &THE_MIGHTSTONE_AND_WEAKSTONE)
            .is_some()
    );
    assert!(s.find_in_graveyard(P0, &ARTIFICERS_DRAGON).is_some());
}

#[test]
fn tocasia_graveyard_ability_is_sorcery_speed() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .graveyard(P0, &[TOCASIA_DIG_SITE_MENTOR, SOL_RING])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let tocasia = s.find_in_graveyard(P0, &TOCASIA_DIG_SITE_MENTOR).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let index = ability_index(&s, tocasia, "Return any number");
    assert!(activate(&s, P0, tocasia, index, vec![obj(ring)], pool()).is_err());
}

// ----- Urza, Prince of Kroog -----------------------------------------------

#[test]
fn urza_prince_of_kroog_pumps_artifact_creatures_you_control() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[URZA_PRINCE_OF_KROOG, YOTIAN_SOLDIER, BEAR_CUB, SOL_RING],
        )
        .battlefield(P1, &[YOTIAN_SOLDIER])
        .build();
    let ours = on_bf(&s, P0, &YOTIAN_SOLDIER);
    let theirs = on_bf(&s, P1, &YOTIAN_SOLDIER);
    assert_eq!(s.power(ours), Some(s.power(theirs).unwrap() + 2));
    assert_eq!(s.toughness(ours), Some(s.toughness(theirs).unwrap() + 2));
    assert_eq!(s.power(on_bf(&s, P0, &BEAR_CUB)), Some(2));
    // Urza himself isn't an artifact.
    assert_eq!(s.power(on_bf(&s, P0, &URZA_PRINCE_OF_KROOG)), Some(2));
}

#[test]
fn urza_prince_of_kroog_copies_an_artifact_as_a_1_1_soldier_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[URZA_PRINCE_OF_KROOG, SOL_RING, BEAR_CUB])
        .battlefield(P1, &[MIND_STONE])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let urza = on_bf(&s, P0, &URZA_PRINCE_OF_KROOG);
    let ring = on_bf(&s, P0, &SOL_RING);
    let index = ability_index(&s, urza, "{6}:");
    // Only artifacts you control.
    for bad in [on_bf(&s, P0, &BEAR_CUB), on_bf(&s, P1, &MIND_STONE)] {
        assert!(activate(&s, P0, urza, index, vec![obj(bad)], pool()).is_err());
    }
    let s = activate(&s, P0, urza, index, vec![obj(ring)], pool()).unwrap();
    let s = resolve_top(&s);
    let copies: Vec<&GameObject> = s
        .permanents()
        .filter(|o| o.card.name == "Sol Ring" && o.card.is_token)
        .collect();
    assert_eq!(copies.len(), 1);
    let c = s.characteristics(copies[0].id).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert!(c.has_subtype("Soldier"));
    // Base 1/1, +2/+2 as an artifact creature under Urza.
    assert_eq!(s.power(copies[0].id), Some(3));
    assert_eq!(s.toughness(copies[0].id), Some(3));
}

// ----- Yotian Dissident ----------------------------------------------------

#[test]
fn yotian_dissident_puts_a_counter_when_an_artifact_you_control_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[YOTIAN_DISSIDENT, BEAR_CUB])
        .hand(P0, &[SOL_RING])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], pool()));
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
}

#[test]
fn yotian_dissident_ignores_nonartifacts_and_opponents_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[YOTIAN_DISSIDENT])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], pool()));
    assert!(s.stack.is_empty() && s.pending.is_none());
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[YOTIAN_DISSIDENT])
        .hand(P1, &[SOL_RING])
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P1, &SOL_RING, vec![], pool()));
    assert!(s.stack.is_empty() && s.pending.is_none());
}

// ----- Yotian Tactician ----------------------------------------------------

#[test]
fn yotian_tactician_pumps_other_soldiers_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[YOTIAN_TACTICIAN, YOTIAN_SOLDIER, BEAR_CUB])
        .battlefield(P1, &[YOTIAN_SOLDIER])
        .build();
    let tactician = on_bf(&s, P0, &YOTIAN_TACTICIAN);
    let ours = on_bf(&s, P0, &YOTIAN_SOLDIER);
    let theirs = on_bf(&s, P1, &YOTIAN_SOLDIER);
    assert_eq!(s.power(ours), Some(s.power(theirs).unwrap() + 1));
    assert_eq!(s.toughness(ours), Some(s.toughness(theirs).unwrap() + 1));
    assert_eq!(s.power(tactician), Some(3), "not itself");
    assert_eq!(s.power(on_bf(&s, P0, &BEAR_CUB)), Some(2));
}
