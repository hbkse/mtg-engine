use crate::helpers::*;
use crate::ids::KINGPINS_ENFORCERS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kingpin's Enforcers: Lifelink
// {2}{B}, Sacrifice an artifact or creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINGPINS_ENFORCERS,
        "Kingpin's Enforcers",
        "{2}{B}",
        &["Human", "Villain"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{B}"),
                Cost::SacrificeMatching(artifact_or_creature()),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}{B}, Sacrifice an artifact or creature: Draw a card."),
    )
}
