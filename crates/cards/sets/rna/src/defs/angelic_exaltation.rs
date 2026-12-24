use crate::helpers::*;
use crate::ids::ANGELIC_EXALTATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Angelic Exaltation: Whenever a creature you control attacks alone, it gets +X/+X until end of turn, where X is the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ANGELIC_EXALTATION, "Angelic Exaltation", "{3}{W}").with_ability(
        Ability::triggered(
            Trigger::attacks_alone(creatures_you_control()),
            vec![],
            Effect::Pump {
                what: Objects::Triggering,
                power: count(creatures_you_control()),
                toughness: count(creatures_you_control()),
            },
        )
        .with_text("Whenever a creature you control attacks alone, it gets +X/+X until end of turn, where X is the number of creatures you control."),
    )
}
