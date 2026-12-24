//! Entwine (rule 702.42): every mode of a modal spell, for an additional
//! cost.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn try_modes(
    s: &GameState,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, card).unwrap();
    let cast = GameAction::cast(P0, card).targets(targets).payment(payment);
    let cast = match modes.as_slice() {
        [one] => cast.mode(Some(*one)),
        _ => cast.modes(modes),
    };
    apply(s, cast.build(), &ApplyFlags::default())
}

fn sacrificing(lands: &[ObjectId]) -> Payment {
    Payment {
        additional: lands
            .iter()
            .map(|l| AdditionalCost::Sacrifice(*l))
            .collect(),
        ..Payment::from_pool()
    }
}

#[test]
fn both_modes_cost_the_entwine_cost() {
    let spell = CardDefinition::instant(OracleId::new("test-entwined"), "Test Entwined", "{R}")
        .modal(vec![
            (vec![TargetSpec::player()], Effect::damage(1, 0)),
            (vec![], Effect::gain_life(2)),
        ])
        .with_ability(Ability::entwine("{1}{R}"));
    let id = spell.oracle_id.clone().unwrap();
    let with = |mana: u32| {
        Scenario::new()
            .card_in_hand(P0, spell.clone())
            .mana(P0, ManaType::Red, mana)
            .build()
    };
    let target = vec![Target::Player(P1)];
    let one = try_modes(&with(1), &id, vec![0], target.clone(), Payment::from_pool()).unwrap();
    assert_eq!(resolve_top(&one).player(P1).life, 19);
    assert!(
        try_modes(
            &with(2),
            &id,
            vec![0, 1],
            target.clone(),
            Payment::from_pool()
        )
        .is_err()
    );
    let both = try_modes(
        &with(3),
        &id,
        vec![0, 1],
        target.clone(),
        Payment::from_pool(),
    )
    .unwrap();
    assert!(both.player(P0).mana_pool.units.is_empty());
    let both = resolve_top(&both);
    assert_eq!((both.player(P1).life, both.player(P0).life), (19, 22));
    // Rule 702.42b: in the order written; each mode once.
    for modes in [vec![1, 0], vec![0, 0]] {
        let targets = vec![Target::Player(P1); 2];
        assert!(try_modes(&with(3), &id, modes, targets, Payment::from_pool()).is_err());
    }
}

#[test]
fn a_cost_that_isnt_mana() {
    let s = Scenario::new()
        .hand(P0, &[SOLAR_TIDE])
        .battlefield(P0, &[PLAINS, PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let lands = s.permanents_controlled_by(P0);
    let tide = |modes, payment| try_modes(&s, &SOLAR_TIDE, modes, vec![], payment);
    assert!(tide(vec![0, 1], Payment::from_pool()).is_err());
    assert!(tide(vec![0, 1], sacrificing(&lands[..1])).is_err());
    // Nothing to sacrifice for without entwining it.
    assert!(tide(vec![0], sacrificing(&lands)).is_err());
    let one = resolve_top(&tide(vec![1], Payment::from_pool()).unwrap());
    assert!(one.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(one.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let both = tide(vec![0, 1], sacrificing(&lands)).unwrap();
    assert!(both.permanents_controlled_by(P0).is_empty());
    let both = resolve_top(&both);
    assert!(both.permanents_controlled_by(P1).is_empty());

    let info = queries::cast_info(&s, s.find_in_hand(P0, &SOLAR_TIDE).unwrap(), false).unwrap();
    let entwine = info.entwine.unwrap();
    assert!(!entwine.costs.is_empty());
    assert_readable("entwine", &entwine.label);
}
