use crate::ids::CRYSTALLINE_ENTITY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Crystalline Entity: Flying
// When this creature enters, if you cast it, destroy all nonartifact creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRYSTALLINE_ENTITY,
        "Crystalline Entity",
        "{8}",
        &["Elemental"],
        7,
        7,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().not_type(CardType::Artifact),
            )),
        )
        .with_text("When this creature enters, if you cast it, destroy all nonartifact creatures."),
    )
}
