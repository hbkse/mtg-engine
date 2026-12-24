use crate::helpers::*;
use crate::ids::SULTAI_FLAYER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sultai Flayer: Whenever a creature you control with toughness 4 or greater dies, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SULTAI_FLAYER,
        "Sultai Flayer",
        "{3}{G}",
        &["Snake", "Shaman"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().min_toughness(4)),
            vec![],
            Effect::gain_life(4),
        )
        .with_text(
            "Whenever a creature you control with toughness 4 or greater dies, you gain 4 life.",
        ),
    )
}
