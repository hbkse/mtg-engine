//! Behaviour tests for the white cards whose first printing in scope is in
//! Jumpstart (JMP): each test puts the card in a position and checks it
//! does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// How many permanents of this subtype the player controls.
fn of_type(s: &GameState, p: PlayerId, subtype: &str) -> usize {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().has_subtype(subtype))
        .count()
}

fn first_of_type(s: &GameState, p: PlayerId, subtype: &str) -> ObjectId {
    s.permanents_controlled_by(p)
        .into_iter()
        .find(|id| s.characteristics(*id).unwrap().has_subtype(subtype))
        .unwrap_or_else(|| panic!("no {subtype}"))
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// Casts the card from hand with the pool and resolves the stack (its enters
/// triggers with it) until a decision is asked for.
fn cast_all(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Goes on to this turn's end step, its triggers on the stack.
fn to_end_step(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::End)
}

/// Blessed Sanctuary: noncombat damage to you and your creatures is
/// prevented, combat damage and life loss aren't.
#[test]
fn blessed_sanctuary_prevents_noncombat_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BLESSED_SANCTUARY, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, ELITE_VANGUARD])
        .hand(P1, &[SHOCK, SHOCK, SHOCK])
        .mana(P1, ManaType::Red, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let vanguard = bf(&s, P1, &ELITE_VANGUARD);
    let shock = |s: &GameState, t: Target| {
        resolve_stack(&cast(s, P1, &SHOCK, vec![t], Payment::from_pool()))
    };
    let s = shock(&s, Target::Player(P0));
    let s = shock(&s, obj(bears));
    let s = shock(&s, obj(vanguard));
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &ELITE_VANGUARD).is_none());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_end_step(&attack(&s, P1, &[giant], P0));
    assert_eq!(s.player(P0).life, 17);
}

/// "Whenever a nontoken creature you control enters, create a 2/2 white
/// Unicorn creature token": the token doesn't make another.
#[test]
fn blessed_sanctuary_breeds_unicorns() {
    let s = Scenario::new()
        .battlefield(P0, &[BLESSED_SANCTUARY])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_all(&s, &GRIZZLY_BEARS, vec![]);
    assert_eq!(of_type(&s, P0, "Unicorn"), 1);
    assert_eq!(pt(&s, first_of_type(&s, P0, "Unicorn")), (2, 2));
}

/// Brightmare: taps up to one target creature; its power in life, tapped
/// already or not.
#[test]
fn brightmare_taps_a_creature_for_life() {
    let s = Scenario::new()
        .hand(P0, &[BRIGHTMARE])
        .battlefield(P1, &[HILL_GIANT])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = cast_all(&s, &BRIGHTMARE, vec![]);
    let giant = bf(&s, P1, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let on = |targets: Vec<Target>| resolve_stack(&choose_targets(&s, P0, targets));
    let tapped = on(vec![obj(giant)]);
    assert!(tapped.object(giant).unwrap().tapped);
    assert_eq!(tapped.player(P0).life, 23);
    assert_eq!(on(vec![obj(angel)]).player(P0).life, 24);
    assert_eq!(on(vec![]).player(P0).life, 20);
}

/// Emiel the Blessed: blinks another creature, and pays {G/W} for a counter
/// on it, two on a Unicorn.
#[test]
fn emiel_blinks_and_blesses() {
    let position = |creature: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[EMIEL_THE_BLESSED, creature.clone()])
            .counters(P0, &creature, CounterKind::PlusOnePlusOne, 3)
            .mana(P0, ManaType::White, 5)
            .build();
        let emiel = bf(&s, P0, &EMIEL_THE_BLESSED);
        let i = ability_index(&s, emiel, "Exile another");
        let paid = |units: Vec<usize>| Payment {
            pool: Some(units),
            ..Payment::default()
        };
        let three = || paid(vec![0, 1, 2]);
        assert!(activate(&s, P0, emiel, i, vec![obj(emiel)], three()).is_err());
        let old = bf(&s, P0, &creature);
        let s = activate(&s, P0, emiel, i, vec![obj(old)], three()).unwrap();
        let s = resolve_top(&s);
        let new = bf(&s, P0, &creature);
        assert_ne!(old, new);
        assert_eq!(plus_ones(&s, new), 0, "a new object");
        let mut s = s;
        while s.pending.is_none() || matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            s = if s.pending.is_some() {
                choose_targets(&s, P0, vec![])
            } else {
                resolve_top(&s)
            };
        }
        let declined = pay(&s, P0, None);
        assert_eq!(plus_ones(&declined, new), 0);
        plus_ones(&pay(&s, P0, Some(paid(vec![0]))), new)
    };
    assert_eq!(position(GRIZZLY_BEARS), 1);
    assert_eq!(position(BRIGHTMARE), 2);
}

/// Steel-Plume Marshal: the other attacking flyers you control get +2/+2.
#[test]
fn steel_plume_marshal_leads_flyers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                STEEL_PLUME_MARSHAL,
                STORM_CROW,
                GRIZZLY_BEARS,
                AIR_ELEMENTAL,
            ],
        )
        .build();
    let at = |c: OracleId| bf(&s, P0, &c);
    let (marshal, crow, bears) = (at(STEEL_PLUME_MARSHAL), at(STORM_CROW), at(GRIZZLY_BEARS));
    let air = at(AIR_ELEMENTAL);
    let s = resolve_stack(&attack(&s, P0, &[marshal, crow, bears], P1));
    assert_eq!(pt(&s, marshal), (3, 3));
    assert_eq!(pt(&s, crow), (3, 4));
    assert_eq!(pt(&s, bears), (2, 2));
    assert_eq!(pt(&s, air), (4, 4), "it stayed home");
}

/// Stone Haven Pilgrim: +1/+1 and lifelink once, with an artifact or an
/// enchantment.
#[test]
fn stone_haven_pilgrim_needs_an_artifact_or_enchantment() {
    for (with, power) in [
        (vec![], 2),
        (vec![SOL_RING], 3),
        (vec![SOL_RING, GLORIOUS_ANTHEM], 4),
    ] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[STONE_HAVEN_PILGRIM])
            .battlefield(P0, &with)
            .battlefield(P1, &[SOL_RING])
            .build();
        let pilgrim = bf(&s, P0, &STONE_HAVEN_PILGRIM);
        let s = attack(&s, P0, &[pilgrim], P1);
        assert_eq!(s.stack.len(), usize::from(!with.is_empty()));
        let s = resolve_stack(&s);
        // Glorious Anthem's +1/+1 besides.
        assert_eq!(pt(&s, pilgrim).0, power);
        assert_eq!(s.has_keyword(pilgrim, Keyword::Lifelink), !with.is_empty());
    }
}

/// Supply Runners: a +1/+1 counter on each other creature you control.
#[test]
fn supply_runners_hand_out_counters() {
    let s = Scenario::new()
        .hand(P0, &[SUPPLY_RUNNERS])
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = cast_all(&s, &SUPPLY_RUNNERS, vec![]);
    assert_eq!(plus_ones(&s, bf(&s, P0, &GRIZZLY_BEARS)), 1);
    assert_eq!(plus_ones(&s, bf(&s, P0, &SUPPLY_RUNNERS)), 0);
    assert_eq!(plus_ones(&s, bf(&s, P0, &SOL_RING)), 0);
    assert_eq!(plus_ones(&s, bf(&s, P1, &HILL_GIANT)), 0);
}

/// Trusty Retriever: a counter on itself, or an artifact or enchantment card
/// back from your graveyard.
#[test]
fn trusty_retriever_grows_or_fetches() {
    let s = Scenario::new()
        .hand(P0, &[TRUSTY_RETRIEVER])
        .graveyard(P0, &[GLORIOUS_ANTHEM, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = cast_all(&s, &TRUSTY_RETRIEVER, vec![]);
    let grown = resolve_stack(&option(&s, P0, 0));
    assert_eq!(plus_ones(&grown, bf(&grown, P0, &TRUSTY_RETRIEVER)), 1);
    let s = option(&s, P0, 1);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let anthem = s.find_in_graveyard(P0, &GLORIOUS_ANTHEM).unwrap();
    let target = |t: ObjectId| GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(t)],
    };
    assert!(apply(&s, target(bears), &ApplyFlags::NONE).is_err());
    let s = resolve_stack(&act(&s, target(anthem)));
    assert!(s.find_in_hand(P0, &GLORIOUS_ANTHEM).is_some());
    assert_eq!(plus_ones(&s, bf(&s, P0, &TRUSTY_RETRIEVER)), 0);
}
