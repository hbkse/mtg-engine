//! Spree (rule 702.172): "Choose one or more modes. As an additional cost
//! to cast this spell, pay the costs associated with those modes."

use crate::common::*;
use mtg_engine::*;

/// A spree instant: {R}, "+ {1} — 1 damage to any target", "+ {2} — you
/// gain 3 life", "+ {R} — draw a card".
fn spree_bolt() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-spree"), "Test Spree", "{R}").spree(vec![
        ("{1}", vec![TargetSpec::any_target()], Effect::damage(1, 0)),
        (
            "{2}",
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(3),
            },
        ),
        ("{R}", vec![], Effect::draw(1)),
    ])
}

fn cast_modes(
    s: &GameState,
    targets: Vec<Target>,
    modes: Vec<usize>,
) -> Result<GameState, InvalidAction> {
    let card = s.player(P0).hand[0];
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .modes(modes)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Rules 702.172 / 702.172a-b / 700.2h / 601.2f: each chosen mode's cost is added to
/// the total cost; choosing two or three adds them all.
#[test]
fn spree_adds_the_costs_of_every_chosen_mode() {
    let board = |red| {
        Scenario::new()
            .card_in_hand(P0, spree_bolt())
            .library(P0, &[crate::cards::ids::FOREST; 3])
            .mana(P0, ManaType::Red, red)
            .build()
    };
    // {R} + {1} + {2} + {R} = 5.
    assert!(cast_modes(&board(4), vec![Target::Player(P1)], vec![0, 1, 2]).is_err());
    let s = cast_modes(&board(5), vec![Target::Player(P1)], vec![0, 1, 2]).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P0).hand.len(), 1);
    // {R} + {1} + {R} = 3: two modes, in the order chosen.
    let s = cast_modes(&board(3), vec![Target::Player(P1)], vec![0, 2]).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert_eq!((s.player(P1).life, s.player(P0).life), (19, 20));
    // One mode: {R} + {2}.
    let s = cast_modes(&board(3), vec![], vec![1]).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(resolve_top(&s).player(P0).life, 23);
}

/// Rule 702.172a: one or more modes: none is refused, and so is the same
/// mode twice (700.2d).
#[test]
fn spree_chooses_at_least_one_mode_each_at_most_once() {
    let s = Scenario::new()
        .card_in_hand(P0, spree_bolt())
        .mana(P0, ManaType::Red, 6)
        .build();
    assert!(cast_modes(&s, vec![], vec![]).is_err(), "no mode");
    let card = s.player(P0).hand[0];
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "no mode"
    );
    assert!(cast_modes(&s, vec![], vec![1, 1]).is_err(), "a mode twice");
}

/// Rule 202.3: the mana value is the printed mana cost's; the modes' costs
/// are additional costs, not part of it.
#[test]
fn a_spree_spells_mana_value_is_its_printed_cost() {
    let s = Scenario::new()
        .card_in_hand(P0, spree_bolt())
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = cast_modes(&s, vec![Target::Player(P1)], vec![0, 1, 2]).unwrap();
    let stack::StackSource::Spell(spell) = s.stack.last().unwrap().source else {
        panic!("a spell")
    };
    assert_eq!(s.characteristics(spell).unwrap().mana_value(), 1);
}

/// Rules 702.172a / 601.2f / 118.9: cast without paying its mana cost, a
/// spree spell still pays the costs of the modes chosen (they're
/// additional costs).
#[test]
fn a_spree_spell_cast_without_paying_its_mana_cost_pays_its_modes_costs() {
    let free_cast = CardDefinition::sorcery(OracleId::new("test-free-cast"), "Free Cast", "{0}")
        .spell(
            vec![],
            Effect::CastIfAble {
                less: 0,
                what: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                player: PlayerRef::Controller,
                free: true,
                optional: true,
                exiled_instead_of_graveyard: false,
                cost: None,
                any_mana: false,
                transformed: false,
                face_down: false,
                spell_max_mana_value: None,
                spells: None,
            },
        );
    let s = Scenario::new()
        .card_in_hand(P0, spree_bolt())
        .card_in_hand(P0, free_cast)
        .library(P0, &[crate::cards::ids::FOREST; 3])
        .mana(P0, ManaType::Red, 3)
        .build();
    let named = |name: &str| {
        *s.player(P0)
            .hand
            .iter()
            .find(|c| s.object(**c).unwrap().card.name == name)
            .unwrap()
    };
    let (spree, free) = (named("Test Spree"), named("Free Cast"));
    let s = resolve_top(&act(&s, GameAction::cast(P0, free).build()));
    let free_spree = |modes: Vec<usize>, targets| {
        GameAction::cast(P0, spree)
            .targets(targets)
            .modes(modes)
            .payment(Payment {
                alternative: Some(AlternativeCost::WithoutPayingManaCost),
                ..Payment::from_pool()
            })
            .build()
    };
    // {1} + {2} + {R} is more than the {R}{R}{R} in the pool.
    assert!(
        apply(
            &s,
            free_spree(vec![0, 1, 2], vec![Target::Player(P1)]),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // {2} + {R}: the mana cost {R} isn't paid, the modes' costs are.
    let cast = act(&s, free_spree(vec![1, 2], vec![]));
    assert_eq!(cast.player(P0).mana_pool.total(), 0);
    let done = resolve_top(&cast);
    assert_eq!(done.player(P0).life, 23);
}
