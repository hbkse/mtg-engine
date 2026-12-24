use crate::helpers::opponents_creature;
use crate::ids::IMPETUOUS_PROTEGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};

// Impetuous Protege: Partner with Proud Mentor (When this creature enters, target player may put Proud Mentor into their hand from their library, then shuffle.)
// Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the greatest power among tapped creatures your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPETUOUS_PROTEGE,
        "Impetuous Protege",
        "{2}{R}",
        &["Human", "Warrior"],
        0,
        4,
    )
    // Rule 702.124j.
    .partner_with("Proud Mentor")
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Pump {
                what: Objects::This,
                // Rule 107.1b: never less than 0.
                power: Amount::at_least_zero(Amount::Aggregate {
                    over: Objects::Matching(opponents_creature().tapped(true)),
                    what: Aggregate::GreatestPower,
                }),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the greatest power among tapped creatures your opponents control."),
    )
}
