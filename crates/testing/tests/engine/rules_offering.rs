//! Offering (rule 702.48): a permanent sacrificed as an additional cost,
//! which pays part of the spell's cost and lets it be cast as an instant.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn offering(id: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Offering(id)],
        ..Payment::from_pool()
    }
}

/// A Goblin with this mana cost; {T}-less "Sacrifice this: Add {R}".
fn goblin(cost: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-goblin"),
        "Test Goblin",
        cost,
        &["Goblin"],
        1,
        1,
    )
}

/// The mana left of `mana` red after casting Patron of the Akki
/// ({4}{R}{R}) by offering a Goblin with that cost.
fn left(cost: &str, mana: u32) -> Option<usize> {
    let s = Scenario::new()
        .hand(P0, &[PATRON_OF_THE_AKKI])
        .permanent(P0, goblin(cost))
        .mana(P0, ManaType::Red, mana)
        .build();
    let id = s.permanents_controlled_by(P0)[0];
    let s = try_cast(&s, P0, &PATRON_OF_THE_AKKI, vec![], offering(id)).ok()?;
    assert!(s.permanents_controlled_by(P0).is_empty());
    Some(s.player(P0).mana_pool.units.len())
}

#[test]
fn the_total_cost_is_reduced_by_the_mana_cost() {
    // Rule 702.48c: {1}{R} off {4}{R}{R}.
    assert_eq!(left("{1}{R}", 4), Some(0));
    assert_eq!(left("{1}{R}", 3), None);
    // Excess colored mana, and a color it doesn't ask for, reduce generic.
    assert_eq!(left("{R}{R}{R}", 3), Some(0));
    assert_eq!(left("{G}{U}", 4), Some(0));
    // No more generic than there is.
    assert_eq!(left("{9}", 2), Some(0));
    assert_eq!(left("{9}", 1), None);
    // No mana cost, no reduction.
    assert_eq!(left("", 6), Some(0));
    assert_eq!(left("", 5), None);
}

#[test]
fn it_can_be_cast_as_an_instant_only_by_paying_it() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[PATRON_OF_THE_AKKI])
        .permanent(P0, goblin("{R}"))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let card = s.find_in_hand(P0, &PATRON_OF_THE_AKKI).unwrap();
    let goblin = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.characteristics(*id).unwrap().has_subtype("Goblin"))
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let with = |p| try_cast(&s, P0, &PATRON_OF_THE_AKKI, vec![], p);
    assert!(matches!(
        with(Payment::from_pool()),
        Err(InvalidAction::SorceryTiming)
    ));
    // Not a Goblin.
    assert!(with(offering(bears)).is_err());
    assert!(with(offering(goblin)).is_ok());
    // One permanent.
    let mut two = offering(goblin);
    two.additional.push(AdditionalCost::Offering(bears));
    assert!(with(two).is_err());

    assert!(queries::can_cast(&s, card, false, None));
    let info = queries::cast_info(&s, card, false).unwrap();
    let choice = info
        .costs
        .iter()
        .find(|c| c.kind == queries::CostChoiceKind::Offering)
        .unwrap();
    assert_eq!(choice.candidates, vec![goblin]);
    assert!(choice.optional);
    // Without the Goblin it can't be cast now.
    let none = act(
        &s,
        GameAction::cast(P0, card).payment(offering(goblin)).build(),
    );
    assert!(none.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn a_permanent_sacrificed_for_mana_cant_be_offered_too() {
    // Rules 601.2g-h: mana abilities come first.
    let s = Scenario::new()
        .hand(P0, &[PATRON_OF_THE_AKKI])
        .permanent(
            P0,
            goblin("{1}{R}").with_ability(Ability::mana_ability(
                vec![Cost::SacrificeThis],
                Effect::add_mana(ManaType::Red),
            )),
        )
        .mana(P0, ManaType::Red, 3)
        .build();
    let id = s.permanents_controlled_by(P0)[0];
    let mut payment = offering(id);
    payment.mana_sources = vec![ManaSource::new(id, 0, None)];
    assert!(try_cast(&s, P0, &PATRON_OF_THE_AKKI, vec![], payment).is_err());
}
