use crate::ids::IMPELLED_GIANT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Impelled Giant: Trample
// Tap an untapped red creature you control other than this creature: This creature gets +X/+0 until end of turn, where X is the power of the creature tapped this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPELLED_GIANT,
        "Impelled Giant",
        "{4}{R}{R}",
        &["Giant", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(ObjectFilter::creature()
                    .color(Color::Red)
                    .you_control()
                    .other()
                    .tapped(false), 1)],
            vec![],
            // Rule 608.2h: the power as the ability resolves, or as it last
            // existed if the creature has left.
            Effect::Pump {
                what: Objects::This,
                power: Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalPowerAsLastExisted,
                },
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Tap an untapped red creature you control other than this creature: This creature gets +X/+0 until end of turn, where X is the power of the creature tapped this way."),
    )
}
