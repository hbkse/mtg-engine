//! Mirage (MIR): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn phased_out(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().phased_out.is_some()
}

/// Turn `turn`'s upkeep, with its triggers on the stack.
fn upkeep_of(s: &GameState, turn: u32) -> GameState {
    advance_until(s, |s| s.turn.number == turn && s.turn.step == Step::Upkeep)
}

#[test]
fn sandbar_crocodile_is_there_every_other_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SANDBAR_CROCODILE])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let id = s.find_on_battlefield(P0, &SANDBAR_CROCODILE).unwrap();
    let s = upkeep_of(&s, 3);
    assert!(phased_out(&s, id));
    let s = upkeep_of(&s, 5);
    assert_eq!(s.find_on_battlefield(P0, &SANDBAR_CROCODILE), Some(id));
}

/// The Aura phases out indirectly and comes back with the creature.
#[test]
fn cloak_of_invisibility_phases_out_with_the_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, WALL_OF_AIR])
        .attached(P0, &CLOAK_OF_INVISIBILITY, P1, &BEAR_CUB)
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let cloak = s.find_on_battlefield(P0, &CLOAK_OF_INVISIBILITY).unwrap();
    let s = upkeep_of(&s, 2);
    assert!(phased_out(&s, bear) && phased_out(&s, cloak));
    let s = upkeep_of(&s, 4);
    assert!(!phased_out(&s, bear) && !phased_out(&s, cloak));
    assert_eq!(s.object(cloak).unwrap().attached_to, Some(bear));
}

/// Any land type can be chosen; the lands phase in even if Shimmer is gone.
#[test]
fn shimmer_gives_lands_of_the_chosen_type_phasing() {
    let s = Scenario::new()
        .hand(P0, &[SHIMMER])
        .mana(P0, ManaType::Blue, 4)
        .battlefield(P1, &[DESERT, ISLAND])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let s = resolve_stack(&cast(&s, P0, &SHIMMER, vec![], Payment::from_pool()));
    let refuse = GameAction::ChooseName {
        player: P0,
        name: "Goblin".into(),
    };
    assert!(apply(&s, refuse, &ApplyFlags::NONE).is_err());
    let s = name(&s, P0, "Desert");
    let desert = s.find_on_battlefield(P1, &DESERT).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = upkeep_of(&s, 2);
    assert!(phased_out(&s, desert) && !phased_out(&s, island));
}

/// Meddle: only a spell whose one target is a creature changes, and only to
/// another creature.
#[test]
fn meddle_changes_a_creature_target() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[MEDDLE])
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = Target::Object(s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap());
    let giant = Target::Object(s.find_on_battlefield(P1, &HILL_GIANT).unwrap());
    let respond = |t| {
        let s = cast(&s, P1, &LIGHTNING_BOLT, vec![t], Payment::from_pool());
        let s = act(&s, GameAction::pass(P1));
        let bolt = vec![Target::Object(s.stack[0].source_object())];
        resolve_top(&cast(&s, P0, &MEDDLE, bolt, Payment::from_pool()))
    };
    assert!(respond(Target::Player(P0)).pending.is_none());
    let s = choose_targets(&respond(bears), P0, vec![giant]);
    assert!(resolve_top(&s).find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Meddle on a spell that divides its damage, all of it on one creature:
/// it has only one target, and all the damage goes to the new one.
#[test]
fn meddle_moves_all_of_a_divided_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[FORKED_BOLT])
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[MEDDLE])
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = Target::Object(s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap());
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(&s, P1, &FORKED_BOLT, vec![bears; 2], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let bolt = vec![Target::Object(s.stack[0].source_object())];
    let s = resolve_top(&cast(&s, P0, &MEDDLE, bolt, Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(giant); 2]);
    assert_eq!(resolve_top(&s).object(giant).unwrap().damage, 2);
}

/// Bazaar of Wonders: exiles every graveyard as it enters, then counters a
/// spell whose name is on a nontoken permanent or a card in a graveyard,
/// and no other.
#[test]
fn bazaar_of_wonders_counters_a_name_already_seen() {
    let s = Scenario::new()
        .hand(P0, &[BAZAAR_OF_WONDERS, SHOCK, SHOCK, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P1, &[SHOCK])
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &BAZAAR_OF_WONDERS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.player(P1).graveyard.is_empty());
    let at = || vec![Target::Player(P1)];
    let s = resolve_stack(&cast(&s, P0, &SHOCK, at(), Payment::from_pool()));
    assert_eq!(s.player(P1).life, 18, "the only Shock left was exiled");
    let s = resolve_stack(&cast(&s, P0, &SHOCK, at(), Payment::from_pool()));
    assert_eq!(s.player(P1).life, 18, "one is in a graveyard now");
    let s = resolve_stack(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Hakim: only in your upkeep and unenchanted, an Aura card returns attached
/// to him; {U}{U}, {T} destroys all his Auras.
#[test]
fn hakim_weaves_auras() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[HAKIM_LOREWEAVER, ISLAND, ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[HOLY_STRENGTH, PACIFISM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let hakim = s.find_on_battlefield(P0, &HAKIM_LOREWEAVER).unwrap();
    let islands = s.permanents_controlled_by(P0)[1..].to_vec();
    let auras = s.player(P0).graveyard.clone();
    let weave = |s: &GameState, aura| {
        let i = ability_index(s, hakim, "Return target Aura");
        activate(
            s,
            P0,
            hakim,
            i,
            vec![Target::Object(aura)],
            Payment::tap(&islands[..2]),
        )
    };
    let s = upkeep_of(&s, 3);
    let on = resolve_top(&weave(&s, auras[0]).unwrap());
    let aura = on.find_on_battlefield(P0, &HOLY_STRENGTH).unwrap();
    assert_eq!(on.object(aura).unwrap().attached_to, Some(hakim));
    assert_eq!(on.power(hakim), Some(3));
    assert!(weave(&on, auras[1]).is_err(), "he's enchanted");
    let i = ability_index(&on, hakim, "Destroy all Auras");
    let off = activate(&on, P0, hakim, i, vec![], Payment::tap(&islands[2..])).unwrap();
    let off = resolve_top(&off);
    assert!(off.find_on_battlefield(P0, &HOLY_STRENGTH).is_none());
    let main = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert!(weave(&main, auras[0]).is_err());
}
