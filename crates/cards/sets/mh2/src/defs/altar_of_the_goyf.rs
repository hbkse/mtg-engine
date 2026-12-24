use crate::helpers::*;
use crate::ids::ALTAR_OF_THE_GOYF;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Altar of the Goyf: Whenever a creature you control attacks alone, it gets +X/+X until end of turn, where X is the number of card types among cards in all graveyards.
// Lhurgoyf creatures you control have trample.
pub fn card() -> CardDefinition {
    let card_types = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::in_zone(FilterZone::Graveyard)),
        what: Aggregate::DistinctCardTypes,
    };
    CardDefinition::artifact(ALTAR_OF_THE_GOYF, "Altar of the Goyf", "{5}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Lhurgoyf"])
        .with_ability(
            Ability::triggered(
                Trigger::attacks_alone(creatures_you_control()),
                vec![],
                Effect::Pump {
                    what: Objects::Triggering,
                    power: card_types(),
                    toughness: card_types(),
                },
            )
            .with_text("Whenever a creature you control attacks alone, it gets +X/+X until end of turn, where X is the number of card types among cards in all graveyards."),
        )
        .with_ability(Ability::grant(
            creatures_you_control().subtype("Lhurgoyf"),
            Keyword::Trample,
        ))
}
