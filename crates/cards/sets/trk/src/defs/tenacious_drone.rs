use crate::helpers::*;
use crate::ids::TENACIOUS_DRONE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Tenacious Drone: When this creature dies, create a 1/1 colorless Borg artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TENACIOUS_DRONE,
        "Tenacious Drone",
        "{1}{B}",
        &["Borg"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_dies(Effect::create_tokens(token("trk", token_ids::BORG), 1)).with_text(
            "When this creature dies, create a 1/1 colorless Borg artifact creature token.",
        ),
    )
}
