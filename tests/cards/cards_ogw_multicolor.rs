//! Behaviour tests for the multicolor Oath of the Gatewatch (OGW) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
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

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

// ----- Baloth Null -----

#[test]
fn baloth_null_returns_up_to_two_creature_cards() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, CLOUD_MANTA, LIGHTNING_BOLT])
        .hand(P0, &[BALOTH_NULL])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 3)
        .build();
    let a = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let b = s.find_in_graveyard(P0, &CLOUD_MANTA).unwrap();
    let s = resolve_top(&cast_pool(&s, &BALOTH_NULL, vec![]));
    let s = settle(&choose_targets(&s, P0, vec![obj(a), obj(b)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &CLOUD_MANTA).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

// ----- Cliffhaven Vampire -----

#[test]
fn cliffhaven_vampire_drains_when_you_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[CLIFFHAVEN_VAMPIRE])
        .hand(P0, &[COURIER_GRIFFIN])
        .mana(P0, ManaType::White, 4)
        .build();
    let v = bf(&s, P0, &CLIFFHAVEN_VAMPIRE);
    assert!(s.has_keyword(v, Keyword::Flying));
    let s = settle(&cast_pool(&s, &COURIER_GRIFFIN, vec![]));
    assert_eq!((life(&s, P0), life(&s, P1)), (22, 19));
}

// ----- Jori En, Ruin Diver -----

#[test]
fn jori_en_draws_on_the_second_spell_only() {
    let s = Scenario::new()
        .battlefield(P0, &[JORI_EN_RUIN_DIVER, BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH, GIANT_GROWTH, GIANT_GROWTH])
        .mana(P0, ManaType::Green, 3)
        .unknown_library(P0, 10)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &GIANT_GROWTH, vec![obj(cub)]));
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = settle(&cast_pool(&s, &GIANT_GROWTH, vec![obj(cub)]));
    assert_eq!(s.player(P0).hand.len(), 2, "one card drawn after one cast");
    let s = settle(&cast_pool(&s, &GIANT_GROWTH, vec![obj(cub)]));
    assert_eq!(s.player(P0).hand.len(), 1, "no draw for the third");
}

// ----- Mina and Denn, Wildborn -----

#[test]
fn mina_and_denn_allows_an_extra_land_and_gives_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[MINA_AND_DENN_WILDBORN, FOREST, BEAR_CUB])
        .hand(P0, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let md = bf(&s, P0, &MINA_AND_DENN_WILDBORN);
    let s = play_land(&s, P0, &FOREST);
    let s = play_land(&s, P0, &ISLAND);
    assert!(try_play_land(&s, &MOUNTAIN).is_err(), "only two");
    let forest = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Forest")
        .unwrap()
        .id;
    let i = ability_index(&s, md, "gains trample");
    let s = settle(
        &activate(
            &s,
            P0,
            md,
            i,
            vec![obj(cub)],
            Payment {
                additional: vec![AdditionalCost::Return(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

fn try_play_land(s: &GameState, land: &OracleId) -> Result<GameState, InvalidAction> {
    let c = s.find_in_hand(P0, land).unwrap();
    apply(s, GameAction::play_land(P0, c).build(), &ApplyFlags::NONE)
}

// ----- Reflector Mage -----

#[test]
fn reflector_mage_bounces_and_stops_recasting_until_your_next_turn() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[REFLECTOR_MAGE])
        .hand(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Green, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &REFLECTOR_MAGE, vec![]));
    let s = settle(&choose_targets(&s, P0, vec![obj(cub)]));
    assert_eq!(
        s.player(P1)
            .hand
            .iter()
            .filter(|id| s.object(**id).unwrap().card.name == "Bear Cub")
            .count(),
        2
    );
    // Neither copy can be cast by its owner.
    let mut t = s.clone();
    t.priority = Some(P1);
    assert!(try_cast(&t, P1, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
}

// ----- Relentless Hunter, Stormchaser Mage, Weapons Trainer -----

#[test]
fn relentless_hunter_pumps_and_tramples() {
    let s = Scenario::new()
        .battlefield(P0, &[RELENTLESS_HUNTER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let h = bf(&s, P0, &RELENTLESS_HUNTER);
    let i = ability_index(&s, h, "gains trample");
    let s = settle(&activate(&s, P0, h, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(h), s.toughness(h)), (Some(4), Some(4)));
    assert!(s.has_keyword(h, Keyword::Trample));
}

#[test]
fn stormchaser_mage_has_flying_haste_and_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMCHASER_MAGE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let m = bf(&s, P0, &STORMCHASER_MAGE);
    assert!(s.has_keyword(m, Keyword::Flying) && s.has_keyword(m, Keyword::Haste));
    let s = settle(&cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]));
    assert_eq!(s.power(m), Some(2));
}

#[test]
fn weapons_trainer_pumps_others_only_with_an_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[WEAPONS_TRAINER, BEAR_CUB])
        .build();
    assert_eq!(s.power(bf(&s, P0, &BEAR_CUB)), Some(2));
    let s = Scenario::new()
        .battlefield(P0, &[WEAPONS_TRAINER, BEAR_CUB, SHORT_SWORD])
        .build();
    assert_eq!(s.power(bf(&s, P0, &BEAR_CUB)), Some(3));
    assert_eq!(s.power(bf(&s, P0, &WEAPONS_TRAINER)), Some(3), "not itself");
}

// ----- Deceiver of Form -----

#[test]
fn deceiver_of_form_copies_a_revealed_creature_onto_the_others() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[DECEIVER_OF_FORM, BEAR_CUB])
        .library(P0, &[CLOUD_MANTA, FOREST])
        .unknown_library(P1, 5)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.characteristics(cub).unwrap().name, "Cloud Manta");
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        option(&s, P0, 0)
    } else {
        s
    };
    let _ = s;
}

/// Joraga Auxiliary: {4}{G}{W}: support 2 (other creatures).
#[test]
fn joraga_auxiliary_supports() {
    let s = Scenario::new()
        .battlefield(P0, &[JORAGA_AUXILIARY, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::White, 1)
        .build();
    let me = s.find_on_battlefield(P0, &JORAGA_AUXILIARY).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        activate(
            &s,
            P0,
            me,
            0,
            vec![Target::Object(me)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            0,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}
