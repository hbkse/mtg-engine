//! Behaviour tests for the black Legends (LEG) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn imprisoned(creature: OracleId, mana: u32) -> Scenario {
    Scenario::new()
        .active_player(P1)
        .battlefield(P1, std::slice::from_ref(&creature))
        .attached(P0, &IMPRISON, P1, &creature)
        .mana(P0, ManaType::Colorless, mana)
}

#[test]
fn imprison_counters_a_tap_ability_or_is_destroyed() {
    let s = imprisoned(PRODIGAL_SORCERER, 1).build();
    let tim = s.find_on_battlefield(P1, &PRODIGAL_SORCERER).unwrap();
    let s = activate(&s, P1, tim, 0, vec![Target::Player(P0)], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let paid = resolve_stack(&pay(&s, P0, Some(Payment::from_pool())));
    assert_eq!(paid.player(P0).life, 20);
    assert!(paid.find_on_battlefield(P0, &IMPRISON).is_some());
    let declined = resolve_stack(&pay(&s, P0, None));
    assert_eq!(declined.player(P0).life, 19);
    assert!(declined.find_on_battlefield(P0, &IMPRISON).is_none());
}

#[test]
fn imprison_ignores_mana_abilities() {
    let s = imprisoned(LLANOWAR_ELVES, 1).build();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let s = activate_for_mana(&s, P1, elves, 0, Payment::default(), ManaType::Green).unwrap();
    assert!(s.stack.is_empty());
}

#[test]
fn imprison_takes_an_attacker_out_of_combat() {
    let s = imprisoned(GRIZZLY_BEARS, 1)
        .step(Step::DeclareAttackers)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&attack(&s, P1, &[bears], P0));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.object(bears).unwrap().attacking.is_none());
    assert!(s.object(bears).unwrap().tapped);
}

#[test]
fn imprison_unblocks_what_the_creature_was_blocking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &IMPRISON, P1, &GRIZZLY_BEARS)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    let s = block(&s, P1, bears, giant);
    let s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.object(bears).unwrap().is_on_battlefield());
}

/// Once the costs are paid (602.2b) it's no longer the enchanted creature, as
/// Illusionist's Bracers' ruling says of the equipped one.
#[test]
fn imprison_misses_a_creature_sacrificed_for_its_ability() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[ELVISH_LYRIST])
        .battlefield(P0, &[HAUNTING_WIND])
        .attached(P0, &IMPRISON, P1, &ELVISH_LYRIST)
        .mana(P1, ManaType::Green, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let l = s.find_on_battlefield(P1, &ELVISH_LYRIST).unwrap();
    let wind = s.find_on_battlefield(P0, &HAUNTING_WIND).unwrap();
    let s = activate(
        &s,
        P1,
        l,
        0,
        vec![Target::Object(wind)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1);
    assert!(
        resolve_stack(&s)
            .find_on_battlefield(P0, &HAUNTING_WIND)
            .is_none()
    );
}

#[test]
fn takklemaggot_moves_to_a_creature_its_host_controller_chooses() {
    let s = Scenario::new()
        .hand(P0, &[MURDER])
        .battlefield(P0, &[HILL_GIANT, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &TAKKLEMAGGOT, P1, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = resolve_stack(&cast(&s, P0, &MURDER, vec![bears], Payment::from_pool()));
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = choose(&s, P1, vec![giant]);
    let aura = s.object(bf(&s, P0, &TAKKLEMAGGOT)).unwrap();
    assert_eq!(aura.attached_to, Some(giant));
}

/// With no creature left it returns as an enchantment that isn't an Aura,
/// and damages the player who controlled the creature.
#[test]
fn takklemaggot_without_a_creature_burns_its_hosts_controller() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .hand(P0, &[MURDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &TAKKLEMAGGOT, P1, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P1, 3)
        .build();
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = resolve_stack(&cast(&s, P0, &MURDER, vec![bears], Payment::from_pool()));
    let aura = bf(&s, P0, &TAKKLEMAGGOT);
    assert!(!s.characteristics(aura).unwrap().has_subtype("Aura"));
    let s = advance_until(&s, |s| s.stack.len() == 1);
    assert_eq!((s.turn.active_player, s.turn.step), (P1, Step::Upkeep));
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
}

fn chains(hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, hand)
        .battlefield(P1, &[CHAINS_OF_MEPHISTOPHELES])
        .library(P0, &[SHOCK, TERROR])
        .mana(P0, ManaType::Blue, 1)
        .build();
    resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()))
}

#[test]
fn chains_of_mephistopheles_makes_a_draw_a_discard_and_a_draw() {
    // Opt scries first.
    let s = keep_all(&chains(&[OPT, FOREST]));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    // With nothing to discard: a card is milled instead.
    let s = keep_all(&chains(&[OPT]));
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.player(P0).hand.is_empty());
}

#[test]
fn chains_of_mephistopheles_spares_the_first_draw_of_the_draw_step() {
    let s = at_upkeep_of(
        Scenario::new()
            .hand(P0, &[FOREST])
            .battlefield(P1, &[CHAINS_OF_MEPHISTOPHELES]),
        P0,
    );
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.player(P0).graveyard.is_empty());
}

#[test]
fn all_hallows_eve_returns_everyones_creatures_two_upkeeps_later() {
    let s = Scenario::new()
        .hand(P0, &[ALL_HALLOWS_EVE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[HILL_GIANT, SHOCK])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .mana(P0, ManaType::Black, 4)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &ALL_HALLOWS_EVE,
        vec![],
        Payment::from_pool(),
    ));
    let scream = CounterKind::Named("scream".into());
    let left = |s: &GameState| {
        s.object(exiled_owned_by(s, P0)[0])
            .unwrap()
            .counter(&scream)
    };
    assert_eq!(left(&s), 2);
    s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!((left(&s), s.turn.active_player), (1, P0));
    s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert!(s.find_in_graveyard(P0, &ALL_HALLOWS_EVE).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let s = advance_until(&s, |s| s.turn.number == 7 && s.turn.step == Step::Draw);
    assert!(s.stack.is_empty());
}

#[test]
fn hellfire_counts_the_creatures_that_died() {
    let s = Scenario::new()
        .hand(P0, &[HELLFIRE])
        .battlefield(P0, &[GRIZZLY_BEARS, SCATHE_ZOMBIES])
        .battlefield(P1, &[HILL_GIANT, DARKSTEEL_MYR])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &HELLFIRE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 15);
    assert!(s.find_on_battlefield(P0, &SCATHE_ZOMBIES).is_some());
}

#[test]
fn the_abyss_lets_the_active_player_choose_the_target() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[THE_ABYSS])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, ORNITHOPTER]),
        P1,
    );
    let thopter = Target::Object(bf(&s, P1, &ORNITHOPTER));
    let bad = GameAction::ChooseTargets {
        player: P1,
        targets: vec![thopter],
    };
    assert!(apply(&s, bad, &ApplyFlags::NONE).is_err());
    let s = choose_targets(&s, P1, vec![Target::Object(bf(&s, P1, &HILL_GIANT))]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

#[test]
fn lesser_werewolf_trades_power_for_a_counter() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LESSER_WEREWOLF, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[CRAW_WURM])
        .build();
    let wolf = bf(&s, P0, &LESSER_WEREWOLF);
    let wurm = bf(&s, P1, &CRAW_WURM);
    let swamps: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&SWAMP))
        .map(|o| o.id)
        .collect();
    let mut s = block(
        &to_declare_blockers(&attack(&s, P0, &[wolf], P1)),
        P1,
        wurm,
        wolf,
    );
    let i = ability_index(&s, wolf, "power is 1 or more");
    for swamp in swamps {
        let target = vec![Target::Object(wurm)];
        s = activate(&s, P0, wolf, i, target, Payment::tap(&[swamp])).unwrap();
        s = resolve_top(&s);
    }
    // The third did nothing: its power was already 0.
    assert_eq!((s.power(wolf), s.toughness(wurm)), (Some(0), Some(2)));
}

#[test]
fn giant_slug_chooses_its_landwalk_next_upkeep() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[GIANT_SLUG])
        .battlefield(P1, &[ISLAND])
        .mana(P0, ManaType::Black, 5)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let slug = bf(&s, P0, &GIANT_SLUG);
    let s = resolve_top(&use_ability(&s, P0, &GIANT_SLUG, "landwalk", vec![]).unwrap());
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(s.turn.active_player, P0);
    let s = name(&s, P0, "Island");
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let walks = |s: &GameState| {
        s.abilities_of(slug)
            .iter()
            .any(|a| matches!(a, Ability::Landwalk(..)))
    };
    assert!(walks(&s));
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert!(!walks(&s));
}
