//! Behaviour tests for the colorless cards of Dominaria United Commander (DMC).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The permanents `player` controls with this name.
fn called(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| {
            o.controller == player
                && s.characteristics(o.id)
                    .is_some_and(|c| c.name.trim_end_matches(" Token") == name)
        })
        .map(|o| o.id)
        .collect()
}

/// The Pendant skips extra turns, and returns tapped your artifact,
/// creature, enchantment and land cards that went to your graveyard from the
/// battlefield this turn: not older ones, milled ones or the opponent's.
#[test]
fn hourglass_pendant_returns_what_was_lost_this_turn() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GERRARDS_HOURGLASS_PENDANT, GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[SERRA_ANGEL])
        .graveyard_this_turn(P0, &[AIR_ELEMENTAL])
        .hand(P0, &[MURDER, MURDER, DEMOLISH])
        .build();
    let (bears, giant, forest) = (
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P1, &HILL_GIANT),
        bf(&s, P0, &FOREST),
    );
    let s = play(&s, P0, &MURDER, vec![Target::Object(bears)]);
    let s = play(&s, P0, &MURDER, vec![Target::Object(giant)]);
    let s = play(&s, P0, &DEMOLISH, vec![Target::Object(forest)]);
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let s =
        resolve_top(&use_ability(&s, P0, &GERRARDS_HOURGLASS_PENDANT, "Return", vec![]).unwrap());
    exiled(&s, &GERRARDS_HOURGLASS_PENDANT);
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
    for card in [&GRIZZLY_BEARS, &FOREST] {
        assert!(s.object(bf(&s, P0, card)).unwrap().tapped);
    }
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

#[test]
fn hourglass_pendant_skips_extra_turns() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GERRARDS_HOURGLASS_PENDANT])
        .hand(P0, &[TIME_WARP])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = play(&s, P0, &TIME_WARP, vec![Target::Player(P0)]);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(s.turn.active_player, P1);
}

/// Obsidian Obelisk: its colored mana pays for multicolored spells only.
#[test]
fn obsidian_obelisk_pays_for_multicolored_spells() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[OBSIDIAN_OBELISK])
        .build();
    let s = play(&s, P0, &OBSIDIAN_OBELISK, vec![]);
    assert!(s.object(bf(&s, P0, &OBSIDIAN_OBELISK)).unwrap().tapped);
    let s = Scenario::new()
        .battlefield(P0, &[OBSIDIAN_OBELISK])
        .hand(P0, &[WATCHWOLF, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let obelisk = bf(&s, P0, &OBSIDIAN_OBELISK);
    let white = Payment {
        mana_sources: vec![ManaSource::new(obelisk, 2, Some(ManaType::White))],
        ..Payment::default()
    };
    assert!(try_cast(&s, P0, &WATCHWOLF, vec![], white.clone()).is_ok());
    assert!(try_cast(&s, P0, &SAVANNAH_LIONS, vec![], white).is_err());
}

/// The Mana Rig: a tapped Powerstone for a multicolored spell; {X}{X}{X}
/// digs X cards deep and keeps at most two.
#[test]
fn mana_rig_digs() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THE_MANA_RIG])
        .hand(P0, &[WATCHWOLF, GRIZZLY_BEARS])
        .library(P0, &[FOREST, HILL_GIANT, SHOCK, ISLAND])
        .build();
    let s = resolve_stack(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(called(&s, P0, "Powerstone").is_empty());
    let s = resolve_stack(&cast(&s, P0, &WATCHWOLF, vec![], Payment::from_pool()));
    assert!(s.object(called(&s, P0, "Powerstone")[0]).unwrap().tapped);
    let rig = bf(&s, P0, &THE_MANA_RIG);
    let i = ability_index(&s, rig, "Look at the top");
    let s = resolve_top(&activate_x(&s, P0, rig, i, vec![], Payment::from_pool(), 3).unwrap());
    let library = s.player(P0).library.clone();
    let too_many = GameAction::ChooseObjects {
        player: P0,
        objects: library[..3].to_vec(),
    };
    assert!(apply(&s, too_many, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![library[0], library[2]]);
    assert!(s.find_in_hand(P0, &FOREST).is_some() && s.find_in_hand(P0, &SHOCK).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(
        s.player(P0).library.last(),
        find_in_library(&s, P0, &HILL_GIANT).as_ref()
    );
}

/// The Peregrine Dynamo copies your abilities from other legendary sources:
/// not a nonlegendary permanent's, nor its own.
#[test]
fn peregrine_dynamo_copies_legendary_abilities() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(
            P0,
            &[
                THE_PEREGRINE_DYNAMO,
                GERRARDS_HOURGLASS_PENDANT,
                MANA_CANNONS,
                SHANID_SLEEPERS_SCOURGE,
            ],
        )
        .hand(P0, &[JODAH_ARCHMAGE_ETERNAL])
        .unknown_library(P0, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &JODAH_ARCHMAGE_ETERNAL,
        vec![],
        Payment::from_pool(),
    );
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(
            &s,
            P0,
            vec![Target::Object(bf(&s, P0, &THE_PEREGRINE_DYNAMO))],
        )
    } else {
        s
    };
    // Shanid's trigger (legendary) and Mana Cannons' (not) over the spell.
    assert_eq!(s.stack.len(), 3);
    let legal = |s: &GameState| -> Vec<bool> {
        s.stack
            .iter()
            .filter(|e| e.ability_id.is_some())
            .map(|e| {
                let t = vec![Target::Object(e.ability_id.unwrap())];
                use_ability(s, P0, &THE_PEREGRINE_DYNAMO, "Copy target", t).is_ok()
            })
            .collect()
    };
    let which = legal(&s);
    assert_eq!(which.iter().filter(|x| **x).count(), 1);
    let shanid = s
        .stack
        .iter()
        .filter_map(|e| e.ability_id)
        .nth(which.iter().position(|x| *x).unwrap())
        .unwrap();
    let s = use_ability(
        &s,
        P0,
        &THE_PEREGRINE_DYNAMO,
        "Copy target",
        vec![Target::Object(shanid)],
    )
    .unwrap();
    let life = s.player(P0).life;
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, life - 1, "the copy");
}

/// Tiller Engine: a land that enters tapped is untapped, or an opponent's
/// nonland permanent is tapped; one that enters untapped does nothing.
#[test]
fn tiller_engine_uses_tapped_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[TILLER_ENGINE])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .hand(P0, &[IZZET_GUILDGATE, FOREST])
        .build();
    let untapped = play_land(&s, P0, &FOREST);
    assert!(untapped.stack.is_empty() && untapped.pending.is_none());
    let s = play_land(&s, P0, &IZZET_GUILDGATE);
    let gate = bf(&s, P0, &IZZET_GUILDGATE);
    let first = resolve_stack(&option(&s, P0, 0));
    assert!(!first.object(gate).unwrap().tapped);
    let second = option(&s, P0, 1);
    let giant = bf(&s, P1, &HILL_GIANT);
    let second = if second.pending.is_some() {
        choose_targets(&second, P0, vec![Target::Object(giant)])
    } else {
        second
    };
    let second = resolve_stack(&second);
    assert!(second.object(giant).unwrap().tapped && second.object(gate).unwrap().tapped);
}
