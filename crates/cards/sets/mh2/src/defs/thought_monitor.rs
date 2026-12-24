use crate::ids::THOUGHT_MONITOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Thought Monitor: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Flying
// When this creature enters, draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOUGHT_MONITOR,
        "Thought Monitor",
        "{6}{U}",
        &["Construct"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Affinity(
        ObjectFilter::permanent().with_type(CardType::Artifact),
    ))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::draw(2))
            .with_text("When this creature enters, draw two cards."),
    )
}
