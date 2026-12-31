use crate::helpers::*;
use crate::ids::TURTLE_POWER;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Turtle Power!: Flash
// Turtles you control get +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TURTLE_POWER, "Turtle Power!", "{2}{G}")
        .with_keywords(&[Flash])
        .with_ability(Ability::anthem(
            ObjectFilter::permanent().you_control().subtype("Turtle"),
            2,
            2,
        ))
}
