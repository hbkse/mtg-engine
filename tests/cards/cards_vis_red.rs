//! Behaviour tests for the red Visions (VIS) cards: each test puts the card in
//! a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The upkeep of turn `turn`, from the end step before it.
fn upkeep_of(s: &GameState, turn: u32) -> GameState {
    advance_until(s, |s| s.turn.number == turn && s.turn.step == Step::Upkeep)
}

/// Elkin Lair: at each upkeep that player exiles a random card, may play it
/// that turn, and puts it into their graveyard at the end step if not.
#[test]
fn elkin_lair_exiles_a_random_card_for_the_turn() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P0)
        .step(Step::End)
        .battlefield(P0, &[ELKIN_LAIR])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SHOCK, SHOCK])
        .hand(P0, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_stack(&upkeep_of(&s, 3));
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 1);
    let shock = exiled_owned_by(&s, P1)[0];
    let land = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let played = cast_from(
        &s,
        P1,
        shock,
        vec![Target::Player(P0)],
        Payment::tap(&[land]),
    )
    .unwrap();
    assert_eq!(resolve_top(&played).player(P0).life, 18);
    assert!(
        cast_from(&s, P0, shock, vec![Target::Player(P1)], Payment::default()).is_err(),
        "only that player"
    );
    let end = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let end = resolve_stack(&end);
    assert!(exiled_owned_by(&end, P1).is_empty());
    assert_eq!(end.player(P1).graveyard.len(), 1);
}

/// Ogre Enforcer: lethal damage from several sources leaves it there; from
/// one source it dies.
#[test]
fn ogre_enforcer_dies_only_to_one_sources_damage() {
    let position = |theirs: &[OracleId]| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[OGRE_ENFORCER])
            .battlefield(P1, theirs)
            .build()
    };
    let after = |s: &GameState| {
        let ogre = s.find_on_battlefield(P0, &OGRE_ENFORCER).unwrap();
        let blocks: Vec<_> = s
            .permanents_controlled_by(P1)
            .into_iter()
            .map(|id| (id, ogre))
            .collect();
        let s = to_declare_blockers(&attack(s, P0, &[ogre], P1));
        let s = try_declare_blocks(&s, P1, &blocks).unwrap();
        advance_until(&s, |s| s.turn.step == Step::PostcombatMain)
    };
    let s = after(&position(&[HILL_GIANT, HILL_GIANT]));
    let ogre = s.find_on_battlefield(P0, &OGRE_ENFORCER).unwrap();
    assert_eq!(s.object(ogre).unwrap().damage, 6);
    let s = after(&position(&[AIR_ELEMENTAL]));
    assert!(s.find_on_battlefield(P0, &OGRE_ENFORCER).is_none());
}

/// Bogardan Phoenix: it comes back once, with a death counter; with one, it
/// is exiled as it dies.
#[test]
fn bogardan_phoenix_rises_once() {
    let s = Scenario::new()
        .battlefield(P0, &[BOGARDAN_PHOENIX])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let burn = |s: &GameState| {
        let phoenix = s.find_on_battlefield(P0, &BOGARDAN_PHOENIX).unwrap();
        resolve_stack(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(phoenix)],
            Payment::from_pool(),
        ))
    };
    let s = burn(&s);
    let phoenix = s.find_on_battlefield(P0, &BOGARDAN_PHOENIX).unwrap();
    assert_eq!(
        s.object(phoenix)
            .unwrap()
            .counters
            .get(&CounterKind::Named("death".into())),
        Some(&1)
    );
    let s = burn(&s);
    assert!(s.find_on_battlefield(P0, &BOGARDAN_PHOENIX).is_none());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Heat Wave: blue creatures can't block yours, and each other blocker costs
/// its controller 1 life.
#[test]
fn heat_wave_charges_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HEAT_WAVE, HILL_GIANT])
        .battlefield(P1, &[AIR_ELEMENTAL, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let theirs = s.permanents_controlled_by(P1);
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    assert!(try_declare_blocks(&s, P1, &[(theirs[0], giant)]).is_err());
    let s = try_declare_blocks(&s, P1, &[(theirs[1], giant), (theirs[2], giant)]).unwrap();
    let s = if s.pending.is_some() {
        pay(&s, P1, Some(Payment::default()))
    } else {
        s
    };
    assert_eq!(s.player(P1).life, 18);
}

/// Mob Mentality: +X/+0 only when every non-Wall creature you control
/// attacks.
#[test]
fn mob_mentality_wants_everyone_in() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS, WALL_OF_STONE])
        .attached(P0, &MOB_MENTALITY, P0, &HILL_GIANT)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(attack(&s, P0, &[giant], P1).stack.is_empty());
    let all = attack(&s, P0, &[giant, bears], P1);
    assert_eq!(all.stack.len(), 1);
    let all = resolve_top(&all);
    assert_eq!((all.power(giant), all.toughness(giant)), (Some(5), Some(3)));
    assert!(all.has_keyword(giant, Keyword::Trample));
}

/// Song of Blood: each creature attacking this turn gets +1/+0 for each
/// creature card it milled.
#[test]
fn song_of_blood_counts_milled_creatures() {
    let s = pool_for(Scenario::new(), P0, "{1}{R}")
        .hand(P0, &[SONG_OF_BLOOD])
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .library(P0, &[HILL_GIANT, FOREST, HILL_GIANT, SHOCK, HILL_GIANT])
        .graveyard(P0, &[HILL_GIANT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &SONG_OF_BLOOD, vec![], Payment::from_pool()));
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    assert_eq!(resolve_top(&s).power(bears), Some(4));
}

/// Hearth Charm's three modes.
#[test]
fn hearth_charm_modes() {
    let s = pool_for(Scenario::new(), P0, "{R}")
        .hand(P0, &[HEARTH_CHARM])
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[ORNITHOPTER])
        .build();
    let find = |p, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    let (giant, bears) = (find(P0, &HILL_GIANT), find(P0, &GRIZZLY_BEARS));
    let thopter = find(P1, &ORNITHOPTER);
    let s = attack(&s, P0, &[bears], P1);
    let go = |mode, targets: Vec<Target>| {
        let card = s.find_in_hand(P0, &HEARTH_CHARM).unwrap();
        let action = GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build();
        apply(&s, action, &ApplyFlags::NONE).map(|s| resolve_top(&s))
    };
    assert!(go(0, vec![Target::Object(giant)]).is_err());
    let dead = go(0, vec![Target::Object(thopter)]).unwrap();
    assert!(dead.object(thopter).is_none());
    let up = go(1, vec![]).unwrap();
    assert_eq!((up.power(bears), up.power(giant)), (Some(3), Some(3)));
    assert!(go(2, vec![Target::Object(giant)]).is_err());
    let past = to_declare_blockers(&go(2, vec![Target::Object(bears)]).unwrap());
    assert!(try_declare_blocks(&past, P1, &[(thopter, bears)]).is_err());
}
