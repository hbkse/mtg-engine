//! Behaviour tests for the black Khans of Tarkir (KTK) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn gy(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_in_graveyard(p, card)
        .unwrap_or_else(|| panic!("{card} not in {p}'s graveyard"))
}

fn in_gy(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// A payment that sacrifices `ids` as additional costs, the rest from the pool.
fn sacrificing(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    }
}

fn delving(ids: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Delve(ids)],
        ..Payment::from_pool()
    }
}

fn morph() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    }
}

/// Casts `card` face down and resolves it: the new permanent.
fn cast_face_down(s: &GameState, card: &OracleId) -> (GameState, ObjectId) {
    let id = s.find_in_hand(P0, card).unwrap();
    let s = act(s, GameAction::cast(P0, id).payment(morph()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    (s, id)
}

fn turn_up(s: &GameState, id: ObjectId) -> GameState {
    act(s, GameAction::turn_face_up(P0, id).payment(morph()).build())
}

// ----- Bellowing Saddlebrute ---------------------------------------------

/// Raid: "you lose 4 life unless you attacked this turn".
#[test]
fn bellowing_saddlebrute_costs_four_life_unless_you_attacked() {
    for attacked in [false, true] {
        let s = Scenario::new()
            .attacked_this_turn(attacked)
            .hand(P0, &[BELLOWING_SADDLEBRUTE])
            .mana(P0, ManaType::Black, 4)
            .build();
        let s = settle(&cast(
            &s,
            P0,
            &BELLOWING_SADDLEBRUTE,
            vec![],
            Payment::from_pool(),
        ));
        let id = bf(&s, P0, &BELLOWING_SADDLEBRUTE);
        assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(5)));
        assert_eq!(life(&s, P0), if attacked { 20 } else { 16 });
    }
}

// ----- Bitter Revelation -------------------------------------------------

#[test]
fn bitter_revelation_takes_two_of_the_top_four_and_costs_two_life() {
    let s = Scenario::new()
        .hand(P0, &[BITTER_REVELATION])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BITTER_REVELATION,
        vec![],
        Payment::from_pool(),
    ));
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![island, swamp]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(in_gy(&s, P0, &FOREST));
    assert!(in_gy(&s, P0, &MOUNTAIN));
    assert_eq!(s.player(P0).library.len(), 1, "the fifth card is untouched");
    assert_eq!(life(&s, P0), 18);
}

// ----- Bloodsoaked Champion ----------------------------------------------

/// Raid — {1}{B}: return this card from your graveyard to the battlefield;
/// only if you attacked this turn. It can't block.
#[test]
fn bloodsoaked_champion_returns_only_after_attacking() {
    let build = |attacked: bool| {
        Scenario::new()
            .attacked_this_turn(attacked)
            .graveyard(P0, &[BLOODSOAKED_CHAMPION])
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let s = build(false);
    let card = gy(&s, P0, &BLOODSOAKED_CHAMPION);
    let i = ability_index(&s, card, "Return this card");
    assert!(activate(&s, P0, card, i, vec![], Payment::from_pool()).is_err());

    let s = build(true);
    let card = gy(&s, P0, &BLOODSOAKED_CHAMPION);
    let i = ability_index(&s, card, "Return this card");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let id = bf(&s, P0, &BLOODSOAKED_CHAMPION);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(1)));
    assert!(s.cant_block(id));
}

// ----- Dead Drop ----------------------------------------------------------

#[test]
fn dead_drop_makes_the_player_sacrifice_two_of_their_choice() {
    let s = Scenario::new()
        .hand(P0, &[DEAD_DROP])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 10)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEAD_DROP,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = choose(&s, P1, vec![bears, cub]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(
        bf(&s, P1, &SERRA_ANGEL),
        angel,
        "their choice: the angel stays"
    );
}

#[test]
fn dead_drop_delves_and_can_target_yourself() {
    let s = Scenario::new()
        .hand(P0, &[DEAD_DROP])
        .graveyard(P0, &[FOREST; 9])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let yard: Vec<ObjectId> = s.player(P0).graveyard.clone();
    assert_eq!(yard.len(), 9);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEAD_DROP,
        vec![Target::Player(P0)],
        delving(yard),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

// ----- Debilitating Injury ------------------------------------------------

#[test]
fn debilitating_injury_gives_minus_two_minus_two() {
    let s = Scenario::new()
        .hand(P0, &[DEBILITATING_INJURY, DEBILITATING_INJURY])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEBILITATING_INJURY,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEBILITATING_INJURY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "2/2 dies"
    );
}

// ----- Despise ------------------------------------------------------------

#[test]
fn despise_takes_a_creature_or_planeswalker_card_only() {
    let s = Scenario::new()
        .hand(P0, &[DESPISE])
        .hand(P1, &[GRIZZLY_BEARS, FOREST, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DESPISE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
        choose(&s, P0, vec![bears])
    } else {
        s
    };
    assert!(in_gy(&s, P1, &GRIZZLY_BEARS));
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    assert!(s.find_in_hand(P1, &SHOCK).is_some());
}

#[test]
fn despise_with_no_creature_card_discards_nothing() {
    let s = Scenario::new()
        .hand(P0, &[DESPISE])
        .hand(P1, &[FOREST, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DESPISE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).hand.len(), 2);
}

// ----- Empty the Pits -----------------------------------------------------

#[test]
fn empty_the_pits_makes_x_tapped_zombies_and_delves() {
    let s = Scenario::new()
        .hand(P0, &[EMPTY_THE_PITS])
        .graveyard(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 6)
        .build();
    let yard: Vec<ObjectId> = s.player(P0).graveyard.clone();
    // {X}{X}{B}{B}{B}{B} with X = 2 is eight mana: two delved, six paid.
    let s = resolve_top(&cast_x(&s, P0, &EMPTY_THE_PITS, vec![], 2, delving(yard)));
    let zombies: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "Zombie Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(zombies.len(), 2);
    for z in zombies {
        assert!(s.object(z).unwrap().tapped);
        assert_eq!((s.power(z), s.toughness(z)), (Some(2), Some(2)));
    }
}

// ----- Grim Haruspex ------------------------------------------------------

#[test]
fn grim_haruspex_draws_when_another_nontoken_creature_you_control_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIM_HARUSPEX, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SHOCK, SHOCK])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 2)
        .build();
    let hand = s.player(P0).hand.len();
    // Their creature dying draws nothing.
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), hand - 1);
    // Our other creature dying draws a card.
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).hand.len(), hand - 2 + 1);
}

#[test]
fn grim_haruspex_dying_itself_draws_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIM_HARUSPEX])
        .hand(P0, &[SHOCK])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = bf(&s, P0, &GRIM_HARUSPEX);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(me)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P0, &GRIM_HARUSPEX));
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Morph {B}: cast face down for {3}, turned up for {B}.
#[test]
fn grim_haruspex_morphs() {
    let s = Scenario::new()
        .hand(P0, &[GRIM_HARUSPEX])
        .mana(P0, ManaType::Black, 4)
        .build();
    let (s, id) = cast_face_down(&s, &GRIM_HARUSPEX);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    let s = turn_up(&s, id);
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(2)));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

// ----- Gurmag Swiftwing, Rotting Mastodon ---------------------------------

#[test]
fn gurmag_swiftwing_has_flying_first_strike_and_haste() {
    let s = Scenario::new().battlefield(P0, &[GURMAG_SWIFTWING]).build();
    let id = bf(&s, P0, &GURMAG_SWIFTWING);
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(2)));
    for k in [Keyword::Flying, Keyword::FirstStrike, Keyword::Haste] {
        assert!(s.has_keyword(id, k));
    }
}

#[test]
fn rotting_mastodon_is_a_two_eight() {
    let s = Scenario::new().battlefield(P0, &[ROTTING_MASTODON]).build();
    let id = bf(&s, P0, &ROTTING_MASTODON);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(8)));
}

// ----- Kheru Bloodsucker --------------------------------------------------

#[test]
fn kheru_bloodsucker_drains_only_for_toughness_four_or_more() {
    let s = Scenario::new()
        .battlefield(P0, &[KHERU_BLOODSUCKER, GRIZZLY_BEARS, KHERU_DREADMAW])
        .mana(P0, ManaType::Black, 6)
        .build();
    let sucker = bf(&s, P0, &KHERU_BLOODSUCKER);
    let i = ability_index(&s, sucker, "Put a +1/+1 counter");
    // Toughness 2: no drain, one counter.
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&activate(&s, P0, sucker, i, vec![], sacrificing(&[bears])).unwrap());
    assert_eq!(counters(&s, sucker), 1);
    assert_eq!((life(&s, P0), life(&s, P1)), (20, 20));
    // Toughness 4: drain 2.
    let dreadmaw = bf(&s, P0, &KHERU_DREADMAW);
    let s = settle(&activate(&s, P0, sucker, i, vec![], sacrificing(&[dreadmaw])).unwrap());
    assert_eq!(counters(&s, sucker), 2);
    assert_eq!((life(&s, P0), life(&s, P1)), (22, 18));
}

#[test]
fn kheru_bloodsucker_ignores_opposing_big_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[KHERU_BLOODSUCKER])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[MURDEROUS_CUT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = settle(&cast(
        &s,
        P0,
        &MURDEROUS_CUT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!((life(&s, P0), life(&s, P1)), (20, 20));
}

/// Ruling: it triggers when it dies itself if its toughness is 4 or greater.
#[test]
fn kheru_bloodsucker_triggers_on_its_own_death_with_toughness_four() {
    let s = Scenario::new()
        .battlefield(P0, &[KHERU_BLOODSUCKER])
        .counters(P0, &KHERU_BLOODSUCKER, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[MURDEROUS_CUT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let sucker = bf(&s, P0, &KHERU_BLOODSUCKER);
    let s = settle(&cast(
        &s,
        P0,
        &MURDEROUS_CUT,
        vec![Target::Object(sucker)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P0, &KHERU_BLOODSUCKER));
    assert_eq!((life(&s, P0), life(&s, P1)), (22, 18));
}

// ----- Kheru Dreadmaw -----------------------------------------------------

#[test]
fn kheru_dreadmaw_gains_life_equal_to_the_sacrificed_creatures_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[KHERU_DREADMAW, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 2)
        .build();
    let maw = bf(&s, P0, &KHERU_DREADMAW);
    assert!(s.has_keyword(maw, Keyword::Defender));
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let i = ability_index(&s, maw, "gain life equal");
    // It can't sacrifice itself ("another creature").
    assert!(activate(&s, P0, maw, i, vec![], sacrificing(&[maw])).is_err());
    let s = settle(&activate(&s, P0, maw, i, vec![], sacrificing(&[angel])).unwrap());
    assert_eq!(life(&s, P0), 24, "Serra Angel has toughness 4");
}

// ----- Krumar Bond-Kin, Sidisi's Pet --------------------------------------

#[test]
fn krumar_bond_kin_morphs() {
    let s = Scenario::new()
        .hand(P0, &[KRUMAR_BOND_KIN])
        .mana(P0, ManaType::Black, 8)
        .build();
    let (s, id) = cast_face_down(&s, &KRUMAR_BOND_KIN);
    assert_eq!(s.player(P0).mana_pool.total(), 5, "{{3}} paid");
    let s = turn_up(&s, id);
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(3)));
    assert_eq!(s.player(P0).mana_pool.total(), 0, "{{4}}{{B}} paid");
}

#[test]
fn sidisis_pet_has_lifelink_and_morphs() {
    let s = Scenario::new()
        .hand(P0, &[SIDISIS_PET])
        .mana(P0, ManaType::Black, 5)
        .build();
    let (s, id) = cast_face_down(&s, &SIDISIS_PET);
    assert!(!s.has_keyword(id, Keyword::Lifelink));
    let s = turn_up(&s, id);
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(4)));
    assert!(s.has_keyword(id, Keyword::Lifelink));
}

// ----- Mardu Skullhunter --------------------------------------------------

#[test]
fn mardu_skullhunter_enters_tapped_and_raid_discards() {
    for attacked in [false, true] {
        let s = Scenario::new()
            .attacked_this_turn(attacked)
            .hand(P0, &[MARDU_SKULLHUNTER])
            .hand(P1, &[FOREST, SHOCK])
            .mana(P0, ManaType::Black, 2)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &MARDU_SKULLHUNTER,
            vec![],
            Payment::from_pool(),
        ));
        let id = bf(&s, P0, &MARDU_SKULLHUNTER);
        assert!(s.object(id).unwrap().tapped, "enters tapped");
        let s = if s.pending.is_some() {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            s
        };
        let s = settle(&s);
        let s = if s.pending.is_some() {
            let shock = s.find_in_hand(P1, &SHOCK).unwrap();
            choose(&s, P1, vec![shock])
        } else {
            s
        };
        assert_eq!(s.player(P1).hand.len(), if attacked { 1 } else { 2 });
    }
}

// ----- Molting Snakeskin --------------------------------------------------

#[test]
fn molting_snakeskin_gives_plus_two_and_regeneration() {
    let s = Scenario::new()
        .hand(P0, &[MOLTING_SNAKESKIN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Black, 4)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOLTING_SNAKESKIN,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(2)));
    let i = ability_index(&s, bears, "Regenerate");
    let s = resolve_top(&activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap());
    // The shield saves it from lethal damage.
    let mut s = s;
    s.priority = Some(P1);
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(bf(&s, P0, &GRIZZLY_BEARS), bears);
    assert!(s.object(bears).unwrap().tapped, "regeneration taps it");
}

// ----- Murderous Cut ------------------------------------------------------

#[test]
fn murderous_cut_delves_and_destroys() {
    let s = Scenario::new()
        .hand(P0, &[MURDEROUS_CUT])
        .graveyard(P0, &[FOREST, FOREST, FOREST, ISLAND])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .build();
    let yard: Vec<ObjectId> = s.player(P0).graveyard.clone();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDEROUS_CUT,
        vec![Target::Object(angel)],
        delving(yard),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(!in_gy(&s, P0, &FOREST), "delved cards are exiled");
    assert!(in_gy(&s, P0, &MURDEROUS_CUT));
}

// ----- Necropolis Fiend ---------------------------------------------------

#[test]
fn necropolis_fiend_exiles_x_cards_for_minus_x_minus_x() {
    let s = Scenario::new()
        .battlefield(P0, &[NECROPOLIS_FIEND])
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[FOREST, FOREST, ISLAND])
        .mana(P0, ManaType::Black, 2)
        .build();
    let fiend = bf(&s, P0, &NECROPOLIS_FIEND);
    assert!(s.has_keyword(fiend, Keyword::Flying));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, fiend, "Exile X cards");
    let exiled: Vec<ObjectId> = s.player(P0).graveyard.iter().take(2).copied().collect();
    let payment = Payment {
        additional: exiled.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    };
    let s = resolve_top(
        &activate_x(&s, P0, fiend, i, vec![Target::Object(angel)], payment, 2).unwrap(),
    );
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert!(s.object(fiend).unwrap().tapped);
}

// ----- Raiders' Spoils ----------------------------------------------------

#[test]
fn raiders_spoils_pumps_and_draws_for_warriors_dealing_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAIDERS_SPOILS, BLOODSOAKED_CHAMPION])
        .unknown_library(P0, 5)
        .build();
    let champ = bf(&s, P0, &BLOODSOAKED_CHAMPION);
    assert_eq!(s.power(champ), Some(3), "+1/+0");
    let hand = s.player(P0).hand.len();
    let s = hit_unblocked_from_attackers(&s, champ);
    let s = settle(&s);
    assert!(s.pending.is_some(), "may pay 1 life");
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    assert_eq!(life(&s, P1), 17);
    assert_eq!(life(&s, P0), 19);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

#[test]
fn raiders_spoils_does_not_trigger_for_nonwarriors() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAIDERS_SPOILS, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = hit_unblocked_from_attackers(&s, bears);
    let s = settle(&s);
    assert!(s.pending.is_none());
    assert_eq!(life(&s, P1), 17, "3 damage with the anthem");
    assert_eq!(life(&s, P0), 20);
}

/// Attacks `attacker` at P1 (declare attackers) and runs to combat damage.
fn hit_unblocked_from_attackers(s: &GameState, attacker: ObjectId) -> GameState {
    let s = attack(s, P0, &[attacker], P1);
    advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

/// Ruling: the life is paid once per Warrior that deals combat damage.
#[test]
fn raiders_spoils_triggers_once_per_warrior() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[RAIDERS_SPOILS, BLOODSOAKED_CHAMPION, MARDU_SKULLHUNTER],
        )
        .unknown_library(P0, 5)
        .build();
    let a = bf(&s, P0, &BLOODSOAKED_CHAMPION);
    let b = bf(&s, P0, &MARDU_SKULLHUNTER);
    let hand = s.player(P0).hand.len();
    let s = attack(&s, P0, &[a, b], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    // Decline the second.
    let s = pay(&s, P0, None);
    let s = settle(&s);
    assert_eq!(life(&s, P0), 19, "one payment only");
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

// ----- Rakshasa's Secret --------------------------------------------------

#[test]
fn rakshasas_secret_discards_two_and_mills_two() {
    let s = Scenario::new()
        .hand(P0, &[RAKSHASAS_SECRET])
        .hand(P1, &[FOREST, ISLAND, SHOCK])
        .library(P0, &[SWAMP, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAKSHASAS_SECRET,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let s = choose(&s, P1, vec![forest, island]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(in_gy(&s, P1, &FOREST) && in_gy(&s, P1, &ISLAND));
    assert!(in_gy(&s, P0, &SWAMP) && in_gy(&s, P0, &MOUNTAIN));
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Retribution of the Ancients ----------------------------------------

#[test]
fn retribution_of_the_ancients_removes_x_counters_for_minus_x_minus_x() {
    let s = Scenario::new()
        .battlefield(P0, &[RETRIBUTION_OF_THE_ANCIENTS, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::Black, 1)
        .build();
    let rite = bf(&s, P0, &RETRIBUTION_OF_THE_ANCIENTS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, rite, "Remove X");
    let payment = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            bears,
            CounterKind::PlusOnePlusOne,
            2,
        )])],
        ..Payment::from_pool()
    };
    let s =
        resolve_top(&activate_x(&s, P0, rite, i, vec![Target::Object(angel)], payment, 2).unwrap());
    assert_eq!(counters(&s, bears), 1);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));
}

// ----- Rite of the Serpent ------------------------------------------------

#[test]
fn rite_of_the_serpent_makes_a_snake_only_if_it_had_a_counter() {
    for counter in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[RITE_OF_THE_SERPENT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 6);
        if counter {
            sc = sc.counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1);
        }
        let s = sc.build();
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = settle(&cast(
            &s,
            P0,
            &RITE_OF_THE_SERPENT,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
        let snakes = s
            .permanents()
            .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "Snake Token")
            .count();
        assert_eq!(snakes, usize::from(counter));
    }
}

/// Ruling: if the creature isn't destroyed (indestructible) but has a
/// +1/+1 counter on it, the Snake is still created.
#[test]
fn rite_of_the_serpent_makes_a_snake_even_if_the_creature_survives() {
    let test_id = OracleId::new("test-indestructible-bear");
    let tough = CardDefinition::creature(
        test_id.clone(),
        "Test Indestructible Bear",
        "{1}{G}",
        &["Bear"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Indestructible]);
    let s = Scenario::new()
        .hand(P0, &[RITE_OF_THE_SERPENT])
        .permanent(P1, tough)
        .counters(P1, &test_id, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Black, 6)
        .build();
    let id = bf(&s, P1, &test_id);
    let s = settle(&cast(
        &s,
        P0,
        &RITE_OF_THE_SERPENT,
        vec![Target::Object(id)],
        Payment::from_pool(),
    ));
    assert!(s.object(id).is_some(), "indestructible: not destroyed");
    let snakes = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "Snake Token")
        .count();
    assert_eq!(snakes, 1);
}

// ----- Shambling Attendants, Gurmag Angler, Sultai Scavenger --------------

#[test]
fn shambling_attendants_delves_and_has_deathtouch() {
    let s = Scenario::new()
        .hand(P0, &[SHAMBLING_ATTENDANTS])
        .graveyard(P0, &[FOREST; 7])
        .mana(P0, ManaType::Black, 1)
        .build();
    let yard: Vec<ObjectId> = s.player(P0).graveyard.clone();
    // Without delve one black mana can't pay {7}{B}.
    assert!(try_cast(&s, P0, &SHAMBLING_ATTENDANTS, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(&s, P0, &SHAMBLING_ATTENDANTS, vec![], delving(yard)));
    let id = bf(&s, P0, &SHAMBLING_ATTENDANTS);
    assert!(s.has_keyword(id, Keyword::Deathtouch));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(5)));
    assert!(s.player(P0).graveyard.is_empty());
}

#[test]
fn gurmag_angler_delves() {
    let s = Scenario::new()
        .hand(P0, &[GURMAG_ANGLER])
        .graveyard(P0, &[FOREST; 6])
        .mana(P0, ManaType::Black, 1)
        .build();
    let yard: Vec<ObjectId> = s.player(P0).graveyard.clone();
    let s = resolve_top(&cast(&s, P0, &GURMAG_ANGLER, vec![], delving(yard)));
    let id = bf(&s, P0, &GURMAG_ANGLER);
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(5)));
}

#[test]
fn sultai_scavenger_delves_and_flies() {
    let s = Scenario::new()
        .hand(P0, &[SULTAI_SCAVENGER])
        .graveyard(P0, &[FOREST; 5])
        .mana(P0, ManaType::Black, 1)
        .build();
    let yard: Vec<ObjectId> = s.player(P0).graveyard.clone();
    let s = resolve_top(&cast(&s, P0, &SULTAI_SCAVENGER, vec![], delving(yard)));
    let id = bf(&s, P0, &SULTAI_SCAVENGER);
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
}

// ----- Unyielding Krumar --------------------------------------------------

#[test]
fn unyielding_krumar_gains_first_strike_for_one_white() {
    let s = Scenario::new()
        .battlefield(P0, &[UNYIELDING_KRUMAR])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let id = bf(&s, P0, &UNYIELDING_KRUMAR);
    assert!(!s.has_keyword(id, Keyword::FirstStrike));
    let i = ability_index(&s, id, "first strike");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(id, Keyword::FirstStrike));
}

#[test]
fn unyielding_krumar_needs_white_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[UNYIELDING_KRUMAR])
        .mana(P0, ManaType::Black, 2)
        .build();
    let id = bf(&s, P0, &UNYIELDING_KRUMAR);
    let i = ability_index(&s, id, "first strike");
    assert!(activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err());
}

// ----- Swarm of Bloodflies ------------------------------------------------

#[test]
fn swarm_of_bloodflies_enters_with_two_counters_and_grows_when_others_die() {
    let s = Scenario::new()
        .hand(P0, &[SWARM_OF_BLOODFLIES])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Black, 5)
        .mana(P1, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWARM_OF_BLOODFLIES,
        vec![],
        Payment::from_pool(),
    ));
    let swarm = bf(&s, P0, &SWARM_OF_BLOODFLIES);
    assert_eq!(counters(&s, swarm), 2);
    assert_eq!((s.power(swarm), s.toughness(swarm)), (Some(2), Some(2)));
    assert!(s.has_keyword(swarm, Keyword::Flying));
    // Any other creature dying, whoever's, adds a counter.
    let cub = bf(&s, P1, &BEAR_CUB);
    let mut s = s;
    s.priority = Some(P1);
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, swarm), 3);
}

/// Rule 702.107a: activates `card`'s outlast ability (its first ability)
/// with `pool`; it taps and gets a +1/+1 counter. Grizzly Bears sits beside
/// it without a counter. Returns the state after it resolves.
fn outlast_check(card: &OracleId, pool: &[(ManaType, u32)]) -> GameState {
    let mut sc = Scenario::new().battlefield(P0, &[card.clone(), GRIZZLY_BEARS]);
    for (kind, n) in pool {
        sc = sc.mana(P0, *kind, *n);
    }
    let s = sc.build();
    let id = s.find_on_battlefield(P0, card).unwrap();
    let mut s = activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap();
    assert!(s.object(id).unwrap().tapped);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    // Rule 602.5d: only as a sorcery, and not again while tapped.
    assert!(activate(&s, P0, id, 0, vec![], Payment::from_pool()).is_err());
    s
}

/// `card` and Grizzly Bears after `card` outlasted: `card` (with a +1/+1
/// counter) has `keyword`, the Bears (without one) don't.
fn outlast_grants(card: &OracleId, pool: &[(ManaType, u32)], keyword: Keyword) {
    let s = outlast_check(card, pool);
    let id = s.find_on_battlefield(P0, card).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(id, keyword), "{card} has {keyword:?}");
    assert!(!s.has_keyword(bears, keyword));
}

/// Disowned Ancestor: "Outlast {1}{B}."
#[test]
fn disowned_ancestor_outlasts() {
    let s = outlast_check(
        &DISOWNED_ANCESTOR,
        &[(ManaType::Black, 1), (ManaType::Colorless, 1)],
    );
    let id = s.find_on_battlefield(P0, &DISOWNED_ANCESTOR).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(5)));
}

/// Mer-Ek Nightblade: "Outlast {B}. Each creature you control with a +1/+1
/// counter on it has deathtouch."
#[test]
fn mer_ek_nightblade_gives_countered_creatures_deathtouch() {
    outlast_grants(
        &MER_EK_NIGHTBLADE,
        &[(ManaType::Black, 1)],
        Keyword::Deathtouch,
    );
}

/// Rules 702.37e, 701.20a: casts `card` face down for {3}, then turns it
/// face up by revealing the other copy in hand (which stays there); returns
/// the state and the permanent, its "turned face up" trigger pending.
fn turn_up_revealing_ktk_b(card: &OracleId, setup: Scenario) -> (GameState, ObjectId) {
    let s = setup
        .hand(P0, &[card.clone(), card.clone()])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let id = s.find_in_hand(P0, card).unwrap();
    let pay = Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, id, vec![], pay).unwrap());
    let fd = *s.battlefield.last().unwrap();
    assert!(s.object(fd).unwrap().face_down);
    let other = s.find_in_hand(P0, card).unwrap();
    let ways = queries::face_up_options(&s, P0);
    assert_eq!(ways.len(), 1);
    assert_eq!(ways[0].reveal_candidates, vec![other]);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, fd)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                additional: vec![AdditionalCost::Reveal(other)],
                ..Payment::default()
            })
            .build(),
    );
    assert!(!s.object(fd).unwrap().face_down);
    assert!(
        s.find_in_hand(P0, card).is_some(),
        "the revealed card stays"
    );
    (s, fd)
}

#[test]
fn ruthless_ripper_turns_face_up_revealing_a_black_card() {
    let (s, id) = turn_up_revealing_ktk_b(&RUTHLESS_RIPPER, Scenario::new());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.has_keyword(id, Keyword::Deathtouch));
}
