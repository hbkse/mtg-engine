use crate::ids::SPIDER_WOMAN_STUNNING_SAVIOR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Spider-Woman, Stunning Savior: Flying
// Venom Blast — Artifacts and creatures your opponents control enter tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_WOMAN_STUNNING_SAVIOR,
        "Spider-Woman, Stunning Savior",
        "{1}{W/U}",
        &["Spider", "Human", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::EntersTapped {
        filter: ObjectFilter::permanent()
            .any_type(&[CardType::Artifact, CardType::Creature])
            .opponent_controls(),
    }))
}
