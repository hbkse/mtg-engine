use crate::ids::DREAMTAIL_HERON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dreamtail Heron: Mutate {3}{U} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Flying
// Whenever this creature mutates, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAMTAIL_HERON,
        "Dreamtail Heron",
        "{4}{U}",
        &["Elemental", "Bird"],
        3,
        4,
    )
    .mutate("{3}{U}")
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(Trigger::this_mutates(), vec![], Effect::draw(1))
            .with_text("Whenever this creature mutates, draw a card."),
    )
}
