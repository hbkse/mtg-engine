//! Behaviour tests for the black Fate Reforged (FRF) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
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

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers a pending trigger-target decision, when there is one.
fn target_if_asked(s: &GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, targets)
    } else {
        s.clone()
    }
}

// ----- Brutal Hordechief --------------------------------------------------

/// Brutal Hordechief: each creature you control that attacks drains the
/// defending player for 1.
#[test]
fn brutal_hordechief_drains_for_each_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[BRUTAL_HORDECHIEF, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = to_declare_attackers(&s);
    let attackers = [bf(&s, P0, &BRUTAL_HORDECHIEF), bf(&s, P0, &GRIZZLY_BEARS)];
    let s = settle(&attack(&s, P0, &attackers, P1));
    assert_eq!(life(&s, P1), 18);
    assert_eq!(life(&s, P0), 22);
}

/// Brutal Hordechief: after its ability, P1's creatures must block if able
/// and P0 declares how they block (P1 can't); the blocks must be legal.
#[test]
fn brutal_hordechief_chooses_the_opponents_blocks() {
    let s = Scenario::new()
        .battlefield(P0, &[BRUTAL_HORDECHIEF, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .mana(P0, ManaType::Red, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let chief = bf(&s, P0, &BRUTAL_HORDECHIEF);
    let i = ability_index(&s, chief, "you choose how those creatures block");
    let s = settle(&activate(&s, P0, chief, i, vec![], Payment::from_pool()).unwrap());
    let s = to_declare_attackers(&s);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&attack(&s, P0, &[bears], P1));
    let s = to_declare_blockers(&s);
    assert_eq!(
        s.pending,
        Some(Decision::DeclareBlockers {
            player: P0,
            defending: Some(P1),
            proposed: vec![],
        })
    );
    let giant = bf(&s, P1, &HILL_GIANT);
    let cub = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_declare_blocks(&s, P1, &[(giant, bears)]).is_err(),
        "not P1's choice"
    );
    assert!(
        try_declare_blocks(&s, P0, &[]).is_err(),
        "they block if able"
    );
    assert!(
        try_declare_blocks(&s, P0, &[(cub, bears)]).is_err(),
        "both must"
    );
    let s = try_declare_blocks(&s, P0, &[(giant, bears), (cub, bears)]).unwrap();
    assert_eq!(s.object(giant).unwrap().blocking, vec![bears]);
    assert_eq!(s.object(cub).unwrap().blocking, vec![bears]);
}

/// Brutal Hordechief: rule 611.2c, an effect changing no characteristics
/// covers creatures the opponent gets later in the turn too: they block if
/// able, as you choose.
#[test]
fn brutal_hordechief_covers_creatures_that_arrive_later() {
    let s = Scenario::new()
        .battlefield(P0, &[BRUTAL_HORDECHIEF, GRIZZLY_BEARS])
        .hand(P1, &[ASHCOAT_BEAR])
        .mana(P0, ManaType::Red, 5)
        .mana(P1, ManaType::Green, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let chief = bf(&s, P0, &BRUTAL_HORDECHIEF);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, chief, "you choose how those creatures block");
    let s = settle(&activate(&s, P0, chief, i, vec![], Payment::from_pool()).unwrap());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(&s, P1, &ASHCOAT_BEAR, vec![], Payment::from_pool()));
    let late = bf(&s, P1, &ASHCOAT_BEAR);
    let s = to_declare_attackers(&s);
    let s = settle(&attack(&s, P0, &[bears], P1));
    let s = to_declare_blockers(&s);
    assert!(
        try_declare_blocks(&s, P0, &[]).is_err(),
        "the later creature blocks if able"
    );
    assert!(try_declare_blocks(&s, P0, &[(late, bears)]).is_ok());
}

/// Brutal Hordechief: without the ability, the defending player declares
/// their own blocks as usual.
#[test]
fn brutal_hordechief_without_its_ability_the_defender_blocks() {
    let s = Scenario::new()
        .battlefield(P0, &[BRUTAL_HORDECHIEF])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = to_declare_attackers(&s);
    let chief = bf(&s, P0, &BRUTAL_HORDECHIEF);
    let s = settle(&attack(&s, P0, &[chief], P1));
    let s = to_declare_blockers(&s);
    assert_eq!(s.pending, Some(Decision::declare_blockers(P1)));
    assert!(try_declare_blocks(&s, P1, &[]).is_ok(), "no requirement");
}

// ----- Ancestral Vengeance ------------------------------------------------

#[test]
fn ancestral_vengeance_shrinks_the_enchanted_and_grows_one_of_yours() {
    let s = Scenario::new()
        .hand(P0, &[ANCESTRAL_VENGEANCE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANCESTRAL_VENGEANCE,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    let s = target_if_asked(&s, P0, vec![obj(bears)]);
    let s = settle(&s);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(3), Some(3)));
    assert_eq!(counters(&s, bears), 1);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

// ----- Archfiend of Depravity ---------------------------------------------

#[test]
fn archfiend_of_depravity_leaves_each_opponent_two_creatures_at_their_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHFIEND_OF_DEPRAVITY, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, SERRA_ANGEL])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let archfiend = bf(&s, P0, &ARCHFIEND_OF_DEPRAVITY);
    assert!(s.has_keyword(archfiend, Keyword::Flying));
    let theirs: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let cub = bf(&s, P1, &BEAR_CUB);
    assert_eq!(theirs.len(), 3);
    // Nothing happens at the end of my own turn.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { player: P1, .. })) || !s.stack.is_empty()
    );
    let s = settle(&s);
    // The opponent chooses the angel and the cub; the other bear is sacrificed.
    let s = choose(&s, P1, vec![angel, cub]);
    assert!(on_bf(&s, P1, &SERRA_ANGEL));
    assert!(on_bf(&s, P1, &BEAR_CUB));
    assert!(!on_bf(&s, P1, &GRIZZLY_BEARS));
    assert!(on_bf(&s, P0, &GRIZZLY_BEARS), "my creatures are untouched");
}

#[test]
fn archfiend_of_depravity_does_nothing_at_my_own_end_step() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ARCHFIEND_OF_DEPRAVITY, GRIZZLY_BEARS, BEAR_CUB, SERRA_ANGEL],
        )
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
    assert!(on_bf(&s, P0, &GRIZZLY_BEARS));
}

/// Ruling: the opponent may spare no creatures, then sacrifices them all.
#[test]
fn archfiend_of_depravity_opponent_may_spare_none() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHFIEND_OF_DEPRAVITY])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    let s = settle(&s);
    let s = choose(&s, P1, vec![]);
    assert!(!on_bf(&s, P1, &GRIZZLY_BEARS));
    assert!(!on_bf(&s, P1, &BEAR_CUB));
    assert!(on_bf(&s, P0, &ARCHFIEND_OF_DEPRAVITY));
}

/// Ancestral Vengeance's ruling: if the Aura makes the creature's toughness
/// 0 the creature and the Aura die, but the enters trigger still applies.
#[test]
fn ancestral_vengeance_on_a_one_toughness_creature_still_gives_the_counter() {
    let s = Scenario::new()
        .hand(P0, &[ANCESTRAL_VENGEANCE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANCESTRAL_VENGEANCE,
        vec![obj(elves)],
        Payment::from_pool(),
    ));
    let s = target_if_asked(&s, P0, vec![obj(bears)]);
    let s = settle(&s);
    assert!(!on_bf(&s, P1, &LLANOWAR_ELVES));
    assert!(in_gy(&s, P0, &ANCESTRAL_VENGEANCE));
    assert_eq!(counters(&s, bears), 1);
}

// ----- Battle Brawler -----------------------------------------------------

#[test]
fn battle_brawler_gets_plus_one_and_first_strike_with_a_red_or_white_permanent() {
    let alone = Scenario::new().battlefield(P0, &[BATTLE_BRAWLER]).build();
    let id = bf(&alone, P0, &BATTLE_BRAWLER);
    assert_eq!(alone.power(id), Some(2));
    assert!(!alone.has_keyword(id, Keyword::FirstStrike));
    for (card, who) in [(BATTERING_CRAGHORN, P0), (SERRA_ANGEL, P0)] {
        let s = Scenario::new()
            .battlefield(P0, &[BATTLE_BRAWLER])
            .battlefield(who, &[card])
            .build();
        let id = bf(&s, P0, &BATTLE_BRAWLER);
        assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(2)));
        assert!(s.has_keyword(id, Keyword::FirstStrike));
    }
    // An opponent's red permanent doesn't count: "you control".
    let s = Scenario::new()
        .battlefield(P0, &[BATTLE_BRAWLER])
        .battlefield(P1, &[BATTERING_CRAGHORN])
        .build();
    let id = bf(&s, P0, &BATTLE_BRAWLER);
    assert_eq!(s.power(id), Some(2));
    assert!(!s.has_keyword(id, Keyword::FirstStrike));
}

// ----- Crux of Fate -------------------------------------------------------

#[test]
fn crux_of_fate_destroys_dragons_or_non_dragons() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[CRUX_OF_FATE])
            .battlefield(P0, &[NOXIOUS_DRAGON, GRIZZLY_BEARS])
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Black, 5)
            .build()
    };
    let s = resolve_top(&cast_mode(
        &setup(),
        P0,
        &CRUX_OF_FATE,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    let s = settle(&s);
    assert!(!on_bf(&s, P0, &NOXIOUS_DRAGON));
    assert!(on_bf(&s, P0, &GRIZZLY_BEARS) && on_bf(&s, P1, &BEAR_CUB));

    let s = resolve_top(&cast_mode(
        &setup(),
        P0,
        &CRUX_OF_FATE,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(on_bf(&s, P0, &NOXIOUS_DRAGON));
    assert!(!on_bf(&s, P0, &GRIZZLY_BEARS) && !on_bf(&s, P1, &BEAR_CUB));
}

// ----- Dark Deal ----------------------------------------------------------

#[test]
fn dark_deal_discards_hands_and_draws_one_fewer() {
    let s = Scenario::new()
        .hand(P0, &[DARK_DEAL, FOREST, ISLAND, SHOCK])
        .hand(P1, &[FOREST, FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &DARK_DEAL, vec![], Payment::from_pool()));
    assert!(!on_bf(&s, P0, &FOREST));
    assert!(in_gy(&s, P0, &FOREST) && in_gy(&s, P0, &ISLAND) && in_gy(&s, P0, &SHOCK));
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "three discarded, three minus one drawn"
    );
    assert_eq!(
        s.player(P1).hand.len(),
        1,
        "two discarded, two minus one drawn"
    );
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

#[test]
fn dark_deal_with_an_empty_hand_draws_nothing() {
    let s = Scenario::new()
        .hand(P0, &[DARK_DEAL])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &DARK_DEAL, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P1).hand.len(), 0);
    assert_eq!(s.player(P0).library.len(), 10);
}

/// Ruling: a player with one card in hand (or none) draws nothing.
#[test]
fn dark_deal_with_one_card_in_hand_draws_nothing() {
    let s = Scenario::new()
        .hand(P0, &[DARK_DEAL])
        .hand(P1, &[FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &DARK_DEAL, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).hand.len(), 0);
    assert_eq!(s.player(P1).library.len(), 10);
    assert!(in_gy(&s, P1, &FOREST));
}

// ----- Diplomacy of the Wastes --------------------------------------------

/// Ruling: the opponent loses 2 life even with no card in hand.
#[test]
fn diplomacy_of_the_wastes_drains_a_player_with_an_empty_hand() {
    let s = Scenario::new()
        .hand(P0, &[DIPLOMACY_OF_THE_WASTES])
        .battlefield(P0, &[BLOODSOAKED_CHAMPION])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIPLOMACY_OF_THE_WASTES,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P1), 18);
}

#[test]
fn diplomacy_of_the_wastes_discards_a_nonland_card_and_a_warrior_costs_two_life() {
    for warrior in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[DIPLOMACY_OF_THE_WASTES])
            .hand(P1, &[FOREST, SHOCK])
            .mana(P0, ManaType::Black, 3);
        if warrior {
            sc = sc.battlefield(P0, &[BLOODSOAKED_CHAMPION]);
        }
        let s = sc.build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &DIPLOMACY_OF_THE_WASTES,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        let s = if s.pending.is_some() {
            let shock = s.find_in_hand(P1, &SHOCK).unwrap();
            choose(&s, P0, vec![shock])
        } else {
            s
        };
        assert!(in_gy(&s, P1, &SHOCK));
        assert!(
            s.find_in_hand(P1, &FOREST).is_some(),
            "lands can't be chosen"
        );
        assert_eq!(life(&s, P1), if warrior { 18 } else { 20 });
    }
}

// ----- Douse in Gloom -----------------------------------------------------

#[test]
fn douse_in_gloom_deals_two_and_gains_two() {
    let s = Scenario::new()
        .hand(P0, &[DOUSE_IN_GLOOM, DOUSE_IN_GLOOM])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 6)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOUSE_IN_GLOOM,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(!on_bf(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(life(&s, P0), 22);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOUSE_IN_GLOOM,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(on_bf(&s, P1, &SERRA_ANGEL), "4 toughness survives");
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert_eq!(life(&s, P0), 24);
}

// ----- Fearsome Awakening -------------------------------------------------

#[test]
fn fearsome_awakening_adds_two_counters_to_a_dragon_only() {
    let s = Scenario::new()
        .hand(P0, &[FEARSOME_AWAKENING, FEARSOME_AWAKENING])
        .graveyard(P0, &[NOXIOUS_DRAGON, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 10)
        .build();
    let dragon = s.find_in_graveyard(P0, &NOXIOUS_DRAGON).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEARSOME_AWAKENING,
        vec![obj(dragon)],
        Payment::from_pool(),
    ));
    let dragon = bf(&s, P0, &NOXIOUS_DRAGON);
    assert_eq!(counters(&s, dragon), 2);
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(6), Some(6)));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEARSOME_AWAKENING,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, bf(&s, P0, &GRIZZLY_BEARS)), 0);
}

// ----- Ghastly Conscription -----------------------------------------------

#[test]
fn ghastly_conscription_manifests_every_creature_card_in_their_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[GHASTLY_CONSCRIPTION])
        .graveyard(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GHASTLY_CONSCRIPTION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let manifested: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.face_down)
        .map(|o| o.id)
        .collect();
    assert_eq!(manifested.len(), 2);
    for id in &manifested {
        assert_eq!((s.power(*id), s.toughness(*id)), (Some(2), Some(2)));
    }
    assert_eq!(s.player(P1).graveyard.len(), 1, "only the Forest is left");
    assert!(in_gy(&s, P1, &FOREST));
    assert!(in_gy(&s, P0, &BEAR_CUB), "my own graveyard is untouched");
}

// ----- Grave Strength -----------------------------------------------------

#[test]
fn grave_strength_mills_three_then_counts_creature_cards() {
    let s = Scenario::new()
        .hand(P0, &[GRAVE_STRENGTH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[BEAR_CUB])
        .library(P0, &[SERRA_ANGEL, FOREST, GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRAVE_STRENGTH,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    // Bear Cub, Serra Angel and the milled Grizzly Bears: three.
    assert_eq!(counters(&s, bears), 3);
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Hooded Assassin ----------------------------------------------------

#[test]
fn hooded_assassin_puts_a_counter_on_itself() {
    let s = Scenario::new()
        .hand(P0, &[HOODED_ASSASSIN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOODED_ASSASSIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = settle(&s);
    let id = bf(&s, P0, &HOODED_ASSASSIN);
    assert_eq!(counters(&s, id), 1);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(3)));
}

#[test]
fn hooded_assassin_destroys_only_a_creature_that_was_dealt_damage() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, HOODED_ASSASSIN])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(on_bf(&s, P1, &SERRA_ANGEL));
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOODED_ASSASSIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    // The undamaged bear isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bears)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(!on_bf(&s, P1, &SERRA_ANGEL));
    assert!(on_bf(&s, P1, &GRIZZLY_BEARS));
}

// ----- Merciless Executioner ----------------------------------------------

#[test]
fn merciless_executioner_makes_each_player_sacrifice_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[MERCILESS_EXECUTIONER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MERCILESS_EXECUTIONER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // I choose between the executioner and the bear.
    let s = choose(&s, P0, vec![bears]);
    assert!(!on_bf(&s, P0, &GRIZZLY_BEARS));
    assert!(on_bf(&s, P0, &MERCILESS_EXECUTIONER));
    assert!(!on_bf(&s, P1, &SERRA_ANGEL));
}

/// Ruling: with no other creature you sacrifice the Executioner itself.
#[test]
fn merciless_executioner_sacrifices_itself_with_no_other_creature() {
    let s = Scenario::new()
        .hand(P0, &[MERCILESS_EXECUTIONER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &MERCILESS_EXECUTIONER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P0, &MERCILESS_EXECUTIONER));
}

// ----- Noxious Dragon -----------------------------------------------------

#[test]
fn noxious_dragon_may_destroy_a_small_creature_when_it_dies() {
    for yes in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[MURDEROUS_CUT])
            .battlefield(P0, &[NOXIOUS_DRAGON])
            .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .mana(P0, ManaType::Black, 5)
            .build();
        let dragon = bf(&s, P0, &NOXIOUS_DRAGON);
        assert!(s.has_keyword(dragon, Keyword::Flying));
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = resolve_top(&cast(
            &s,
            P0,
            &MURDEROUS_CUT,
            vec![obj(dragon)],
            Payment::from_pool(),
        ));
        assert!(in_gy(&s, P0, &NOXIOUS_DRAGON));
        // Serra Angel (mana value 5) isn't a legal target.
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(bf(&s, P1, &SERRA_ANGEL))],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        let s = choose_targets(&s, P0, vec![obj(bears)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(yes));
        assert_eq!(on_bf(&s, P1, &GRIZZLY_BEARS), !yes);
        assert!(on_bf(&s, P1, &SERRA_ANGEL));
    }
}

// ----- Orc Sureshot -------------------------------------------------------

#[test]
fn orc_sureshot_shrinks_an_opposing_creature_when_another_of_yours_enters() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[ORC_SURESHOT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = target_if_asked(&s, P0, vec![obj(angel)]);
    let s = settle(&s);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(3), Some(3)));
}

#[test]
fn orc_sureshot_ignores_itself_and_opposing_creatures_entering() {
    let s = Scenario::new()
        .hand(P0, &[ORC_SURESHOT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &ORC_SURESHOT, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty() && s.pending.is_none(), "not itself");
    let s = Scenario::new()
        .hand(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[ORC_SURESHOT])
        .battlefield(P1, &[SERRA_ANGEL])
        .active_player(P1)
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty() && s.pending.is_none(), "not theirs");
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert_eq!(s.power(angel), Some(4));
}

// ----- Palace Siege -------------------------------------------------------

fn to_my_next_upkeep(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.number == 3 && (!s.stack.is_empty() || s.pending.is_some())
    })
}

#[test]
fn palace_siege_khans_returns_a_creature_card_each_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[PALACE_SIEGE])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &PALACE_SIEGE, vec![], Payment::from_pool()));
    let s = option(&s, P0, 0);
    let s = to_my_next_upkeep(&s);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = target_if_asked(&s, P0, vec![obj(bears)]);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(in_gy(&s, P0, &FOREST), "only creature cards");
    assert_eq!(life(&s, P1), 20, "no Dragons drain");
}

#[test]
fn palace_siege_dragons_drains_two_each_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[PALACE_SIEGE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &PALACE_SIEGE, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    let s = to_my_next_upkeep(&s);
    let s = settle(&s);
    assert_eq!((life(&s, P0), life(&s, P1)), (22, 18));
    assert!(in_gy(&s, P0, &GRIZZLY_BEARS), "no Khans return");
}

// ----- Reach of Shadows ---------------------------------------------------

#[test]
fn reach_of_shadows_destroys_only_colored_creatures() {
    let id = OracleId::new("test-colorless-creature");
    let colorless =
        CardDefinition::creature(id.clone(), "Test Colorless", "{2}", &["Construct"], 2, 2);
    let s = Scenario::new()
        .hand(P0, &[REACH_OF_SHADOWS, REACH_OF_SHADOWS])
        .battlefield(P1, &[SERRA_ANGEL])
        .permanent(P1, colorless)
        .mana(P0, ManaType::Black, 10)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let plain = bf(&s, P1, &id);
    assert!(
        try_cast(
            &s,
            P0,
            &REACH_OF_SHADOWS,
            vec![obj(plain)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &REACH_OF_SHADOWS,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &SERRA_ANGEL));
}

// ----- Sibsig Host, Sibsig Muckdraggers -----------------------------------

#[test]
fn sibsig_host_mills_each_player_three() {
    let s = Scenario::new()
        .hand(P0, &[SIBSIG_HOST])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = settle(&cast(&s, P0, &SIBSIG_HOST, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    let id = bf(&s, P0, &SIBSIG_HOST);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(6)));
}

#[test]
fn sibsig_muckdraggers_delves_and_returns_a_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[SIBSIG_MUCKDRAGGERS])
        .graveyard(
            P0,
            &[
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::Black, 1)
        .build();
    let delved: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id != Some(GRIZZLY_BEARS.clone()))
        .collect();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIBSIG_MUCKDRAGGERS,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Delve(delved)],
            ..Payment::from_pool()
        },
    ));
    let s = target_if_asked(&s, P0, vec![obj(bears)]);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Sultai Emissary ----------------------------------------------------

#[test]
fn sultai_emissary_manifests_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SULTAI_EMISSARY])
        .hand(P0, &[SHOCK])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = bf(&s, P0, &SULTAI_EMISSARY);
    let s = settle(&cast(&s, P0, &SHOCK, vec![obj(me)], Payment::from_pool()));
    assert!(in_gy(&s, P0, &SULTAI_EMISSARY));
    let manifested: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.face_down)
        .map(|o| o.id)
        .collect();
    assert_eq!(manifested.len(), 1);
    assert_eq!(s.power(manifested[0]), Some(2));
}

// ----- Sultai Runemark ----------------------------------------------------

#[test]
fn sultai_runemark_gives_deathtouch_with_a_green_or_blue_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .attached(P0, &SULTAI_RUNEMARK, P0, &SERRA_ANGEL)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(6), Some(6)));
    assert!(!s.has_keyword(angel, Keyword::Deathtouch));
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .attached(P0, &SULTAI_RUNEMARK, P0, &SERRA_ANGEL)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &SERRA_ANGEL), Keyword::Deathtouch));
    // An opponent's green permanent doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &SULTAI_RUNEMARK, P0, &SERRA_ANGEL)
        .build();
    assert!(!s.has_keyword(bf(&s, P0, &SERRA_ANGEL), Keyword::Deathtouch));
}

// ----- Tasigur, the Golden Fang, Tasigur's Cruelty ------------------------

#[test]
fn tasigur_delves_and_an_opponent_chooses_the_card_you_return() {
    let s = Scenario::new()
        .hand(P0, &[TASIGUR_THE_GOLDEN_FANG])
        .graveyard(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, SHOCK])
        .library(P0, &[BEAR_CUB, FOREST, ISLAND])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 4)
        .build();
    let fodder: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(FOREST.clone()))
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TASIGUR_THE_GOLDEN_FANG,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Delve(fodder)],
            ..Payment::from_pool()
        },
    ));
    let tasigur = bf(&s, P0, &TASIGUR_THE_GOLDEN_FANG);
    assert_eq!((s.power(tasigur), s.toughness(tasigur)), (Some(4), Some(5)));
    let i = ability_index(&s, tasigur, "Mill two cards");
    let s = resolve_top(&activate(&s, P0, tasigur, i, vec![], Payment::from_pool()).unwrap());
    // The graveyard now has Shock and Bear Cub (nonland) and a Forest: the
    // opponent picks.
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P1, vec![cub]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(in_gy(&s, P0, &SHOCK));
}

#[test]
fn tasigurs_cruelty_makes_each_opponent_discard_two() {
    let s = Scenario::new()
        .hand(P0, &[TASIGURS_CRUELTY])
        .hand(P1, &[FOREST, ISLAND, SHOCK])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TASIGURS_CRUELTY,
        vec![],
        Payment::from_pool(),
    ));
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = choose(&s, P1, vec![forest, shock]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_in_hand(P1, &ISLAND).is_some());
}

// ----- Qarsi High Priest --------------------------------------------------

#[test]
fn qarsi_high_priest_sacrifices_another_creature_to_manifest() {
    let s = Scenario::new()
        .battlefield(P0, &[QARSI_HIGH_PRIEST, GRIZZLY_BEARS])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let priest = bf(&s, P0, &QARSI_HIGH_PRIEST);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, priest, "Manifest");
    // "Another creature": it can't sacrifice itself.
    let pay = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, priest, i, vec![], pay(priest)).is_err());
    let s = resolve_top(&activate(&s, P0, priest, i, vec![], pay(bears)).unwrap());
    assert!(!on_bf(&s, P0, &GRIZZLY_BEARS));
    assert!(s.object(priest).unwrap().tapped);
    let face_down: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.face_down)
        .map(|o| o.id)
        .collect();
    assert_eq!(face_down.len(), 1);
    assert_eq!(s.power(face_down[0]), Some(2));
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Rule 702.109a: casts `card` from hand for its dash cost out of `pool`; it
/// has haste and returns to its owner's hand at the beginning of the next
/// end step. Returns the state with it on the battlefield.
fn dash_check(card: &OracleId, pool: &[(ManaType, u32)]) -> GameState {
    let mut sc = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5]);
    for (kind, n) in pool {
        sc = sc.mana(P0, *kind, *n);
    }
    let s = sc.build();
    let id = s.find_in_hand(P0, card).unwrap();
    let pay = Payment {
        alternative: Some(AlternativeCost::Dash),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, id, vec![], pay).unwrap());
    let perm = s
        .find_on_battlefield(P0, card)
        .expect("dashed onto the battlefield");
    assert!(s.has_keyword(perm, Keyword::Haste), "dashed: haste");
    let later = through_end_step(&s);
    assert!(later.find_on_battlefield(P0, card).is_none());
    assert!(later.find_in_hand(P0, card).is_some(), "returned to hand");
    s
}

/// Declares `attacker` (P0's) attacking P1 and resolves what triggered,
/// stopping at a decision.
fn attack_with(s: &GameState, attacker: ObjectId) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let mut s = attack(&s, P0, &[attacker], P1);
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Alesha's Vanguard: "Dash {2}{B}."
#[test]
fn aleshas_vanguard_dashes() {
    dash_check(
        &ALESHAS_VANGUARD,
        &[(ManaType::Black, 1), (ManaType::Colorless, 2)],
    );
}

/// Mardu Shadowspear: "Whenever this creature attacks, each opponent loses
/// 1 life. Dash {1}{B}."
#[test]
fn mardu_shadowspear_drains_on_attack_and_dashes() {
    let s = dash_check(
        &MARDU_SHADOWSPEAR,
        &[(ManaType::Black, 1), (ManaType::Colorless, 1)],
    );
    let id = s.find_on_battlefield(P0, &MARDU_SHADOWSPEAR).unwrap();
    // Haste: it attacks the turn it was dashed.
    let s = attack_with(&s, id);
    assert_eq!(s.player(P1).life, 19);
}

/// Mardu Strike Leader: "Whenever this creature attacks, create a 2/1 black
/// Warrior creature token. Dash {3}{B}."
#[test]
fn mardu_strike_leader_makes_a_warrior_on_attack_and_dashes() {
    let s = dash_check(
        &MARDU_STRIKE_LEADER,
        &[(ManaType::Black, 1), (ManaType::Colorless, 3)],
    );
    let id = s.find_on_battlefield(P0, &MARDU_STRIKE_LEADER).unwrap();
    let s = attack_with(&s, id);
    let warrior = s
        .find_on_battlefield_named(P0, "Warrior Token")
        .expect("a Warrior token");
    assert_eq!((s.power(warrior), s.toughness(warrior)), (Some(2), Some(1)));
}

/// Rules 702.66a, 613.1f: it has the listed keywords of the creature cards
/// its delve exiled (Serra Angel: flying and vigilance), not of other cards.
#[test]
fn soulflayer_has_the_keywords_of_the_creature_cards_it_delved() {
    let s = Scenario::new()
        .graveyard(P0, &[SERRA_ANGEL, FOREST])
        .hand(P0, &[SOULFLAYER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let yard = s.player(P0).graveyard.clone();
    let id = s.find_in_hand(P0, &SOULFLAYER).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            id,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Delve(yard)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let flayer = s.find_on_battlefield(P0, &SOULFLAYER).unwrap();
    assert!(s.has_keyword(flayer, Keyword::Flying));
    assert!(s.has_keyword(flayer, Keyword::Vigilance));
    assert!(!s.has_keyword(flayer, Keyword::Trample));
}
