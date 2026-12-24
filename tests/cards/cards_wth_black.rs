//! Behaviour tests for the black Weatherlight (WTH) cards: each test puts the card in
//! a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The upkeep of turn `turn`, from the end step before it.
fn upkeep_of(s: &GameState, turn: u32) -> GameState {
    advance_until(s, |s| s.turn.number == turn && s.turn.step == Step::Upkeep)
}

/// Circling Vultures: discarded any time you could cast an instant; at your
/// upkeep it's sacrificed unless the top creature card of your graveyard is
/// exiled.
#[test]
fn circling_vultures_feeds_or_dies() {
    let position = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[CIRCLING_VULTURES])
            .graveyard(P0, graveyard)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        resolve_top(&upkeep_of(&s, 3))
    };
    let s = position(&[]);
    assert!(s.find_on_battlefield(P0, &CIRCLING_VULTURES).is_none());
    let s = position(&[HILL_GIANT, GRIZZLY_BEARS, SHOCK]);
    assert!(
        option(&s, P0, 1)
            .find_on_battlefield(P0, &CIRCLING_VULTURES)
            .is_none()
    );
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &CIRCLING_VULTURES).is_some());
    let gone = exiled_owned_by(&s, P0);
    assert_eq!(gone.len(), 1);
    let top = s.object(gone[0]).unwrap().card.name.clone();
    let left: Vec<_> = s
        .player(P0)
        .graveyard
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(top, "Grizzly Bears", "left: {left:?}");
}

/// Spinning Darkness: free by exiling the top three black cards of your
/// graveyard, whatever lies between them, and no others.
#[test]
fn spinning_darkness_exiles_the_top_three_black_cards() {
    let s = Scenario::new()
        .hand(P0, &[SPINNING_DARKNESS])
        .graveyard(
            P0,
            &[
                TERROR,
                DARK_RITUAL,
                SHOCK,
                DARK_RITUAL,
                DARK_RITUAL,
                HILL_GIANT,
            ],
        )
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let black: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.colors.contains(&Color::Black))
        .collect();
    let go = |ids: &[ObjectId]| {
        try_cast(
            &s,
            P0,
            &SPINNING_DARKNESS,
            vec![Target::Object(giant)],
            Payment {
                alternative: Some(AlternativeCost::Printed),
                additional: ids.iter().copied().map(AdditionalCost::Exile).collect(),
                ..Payment::default()
            },
        )
    };
    assert_eq!(black.len(), 4);
    assert!(go(&black[..3]).is_err());
    let s = resolve_top(&go(&black[1..]).unwrap());
    assert!(s.object(giant).is_none());
    assert_eq!(s.player(P0).life, 23);
    assert!(s.object(black[0]).is_some());
}

/// Coils of the Medusa: sacrificed, it destroys the non-Wall creatures
/// blocking the creature it was on.
#[test]
fn coils_of_the_medusa_stone_the_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[AIR_ELEMENTAL, WALL_OF_STONE, GRIZZLY_BEARS])
        .attached(P0, &COILS_OF_THE_MEDUSA, P0, &HILL_GIANT)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let coils = s.find_on_battlefield(P0, &COILS_OF_THE_MEDUSA).unwrap();
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(4), Some(2)));
    let theirs = s.permanents_controlled_by(P1);
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    let s = try_declare_blocks(&s, P1, &[(theirs[0], giant), (theirs[1], giant)]).unwrap();
    let i = ability_index(&s, coils, "Sacrifice this Aura");
    let s = resolve_top(&activate(&s, P0, coils, i, vec![], Payment::default()).unwrap());
    let left: Vec<bool> = theirs.iter().map(|id| s.object(*id).is_some()).collect();
    assert_eq!(left, [false, true, true]);
}

/// Bone Dancer: unblocked, you may take the top creature card of the
/// defending player's graveyard instead of dealing combat damage.
#[test]
fn bone_dancer_trades_damage_for_a_creature() {
    let position = |graveyard: &[OracleId]| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BONE_DANCER])
            .graveyard(P1, graveyard)
            .build()
    };
    let s = position(&[HILL_GIANT, GRIZZLY_BEARS, SHOCK]);
    let it = s.find_on_battlefield(P0, &BONE_DANCER).unwrap();
    let s = advance_until(&attack(&s, P0, &[it], P1), |s| {
        s.turn.step == Step::DeclareBlockers && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let end = |s: &GameState| advance_until(s, |s| s.turn.step == Step::PostcombatMain);
    let took = end(&option(&s, P0, 1));
    assert_eq!(took.player(P1).life, 20);
    assert!(took.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(end(&option(&s, P0, 0)).player(P1).life, 18);
    let s = position(&[SHOCK]);
    let it = s.find_on_battlefield(P0, &BONE_DANCER).unwrap();
    assert_eq!(end(&attack(&s, P0, &[it], P1)).player(P1).life, 18);
}

/// Haunting Misery: 1 damage for each creature card exiled for it.
#[test]
fn haunting_misery_burns_your_dead() {
    let s = pool_for(Scenario::new(), P0, "{1}{B}{B}")
        .hand(P0, &[HAUNTING_MISERY])
        .graveyard(P0, &[HILL_GIANT, GRIZZLY_BEARS, SHOCK])
        .build();
    let dead = s.player(P0).graveyard.clone();
    let go = |ids: &[ObjectId]| {
        let payment = Payment {
            additional: ids.iter().copied().map(AdditionalCost::Exile).collect(),
            ..Payment::from_pool()
        };
        try_cast(&s, P0, &HAUNTING_MISERY, vec![Target::Player(P1)], payment)
    };
    let noncreature = *dead
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Shock")
        .unwrap();
    assert!(go(&[noncreature]).is_err());
    let creatures: Vec<ObjectId> = dead.into_iter().filter(|id| *id != noncreature).collect();
    let s = resolve_top(&go(&creatures).unwrap());
    assert_eq!(s.player(P1).life, 18);
}

/// Urborg Justice: a creature for each of yours that died this turn.
#[test]
fn urborg_justice_takes_one_for_each_of_yours() {
    let s = pool_for(Scenario::new(), P0, "{B}{B}")
        .hand(P0, &[URBORG_JUSTICE, PYROCLASM])
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL, SERRA_ANGEL])
        .build();
    let theirs = s.permanents_controlled_by(P1);
    let red = Payment {
        pool: None,
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &PYROCLASM, vec![], red));
    let s = resolve_top(&cast(
        &s,
        P0,
        &URBORG_JUSTICE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P1, theirs[..2].to_vec());
    assert_eq!(s.permanents_controlled_by(P1), theirs[2..]);
}
