use crate::helpers::*;
use crate::ids::THOUGHTWEFT_IMBUER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Thoughtweft Imbuer: Whenever a creature you control attacks alone, it gets +X/+X until end of turn, where X is the number of Kithkin you control.
pub fn card() -> CardDefinition {
    // "Kithkin you control": permanents of that type (a Kindred one too).
    let kithkin = count(ObjectFilter::permanent().you_control().subtype("Kithkin"));
    CardDefinition::creature(
        THOUGHTWEFT_IMBUER,
        "Thoughtweft Imbuer",
        "{3}{W}",
        &["Kithkin", "Advisor"],
        0,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(creatures_you_control()),
            vec![],
            Effect::Pump {
                what: Objects::Triggering,
                power: kithkin.clone(),
                toughness: kithkin,
            },
        )
        .with_text("Whenever a creature you control attacks alone, it gets +X/+X until end of turn, where X is the number of Kithkin you control."),
    )
}
