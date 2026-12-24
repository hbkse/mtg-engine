use crate::helpers::*;
use crate::ids::DESPERATE_FARMER_DEPRAVED_HARVESTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

// Desperate Farmer: Lifelink
// When another creature you control dies, transform this creature.
// // Depraved Harvester: Lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DESPERATE_FARMER_DEPRAVED_HARVESTER,
        "Desperate Farmer",
        "{2}{B}",
        &["Human", "Peasant"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other()),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("When another creature you control dies, transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            DESPERATE_FARMER_DEPRAVED_HARVESTER,
            "Depraved Harvester",
            "",
            &["Human", "Knight"],
            4,
            3,
        )
        .with_color_indicator(&[Color::Black])
        .with_keywords(&[Keyword::Lifelink]),
    )
}
