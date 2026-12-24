use crate::helpers::*;
use crate::ids::THRABEN_GARGOYLE_STONEWING_ANTAGONIZER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Thraben Gargoyle: Defender
// {6}: Transform this creature.
// // Stonewing Antagonizer: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRABEN_GARGOYLE_STONEWING_ANTAGONIZER,
        "Thraben Gargoyle",
        "{1}",
        &["Gargoyle"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(vec![mana("{6}")], vec![], Effect::Transform(Objects::This))
            .with_text("{6}: Transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            THRABEN_GARGOYLE_STONEWING_ANTAGONIZER,
            "Stonewing Antagonizer",
            "",
            &["Gargoyle", "Horror"],
            4,
            2,
        )
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying]),
    )
}
