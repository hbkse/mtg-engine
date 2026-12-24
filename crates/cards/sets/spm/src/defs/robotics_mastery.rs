use crate::helpers::*;
use crate::ids::ROBOTICS_MASTERY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Robotics Mastery: Flash
// Enchant creature
// When this Aura enters, create two 1/1 colorless Robot artifact creature tokens with flying.
// Enchanted creature gets +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ROBOTICS_MASTERY,
        "Robotics Mastery",
        "{4}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("spm", token_ids::ROBOT_1_1_COLORLESS_ARTIFACT_FLYING),
            2,
        ))
        .with_text(
            "When this Aura enters, create two 1/1 colorless Robot artifact creature tokens with flying.",
        ),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
}
