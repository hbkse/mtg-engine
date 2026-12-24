use crate::ids::ILLUSORY_DEMON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Illusory Demon: Flying
// When you cast a spell, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ILLUSORY_DEMON,
        "Illusory Demon",
        "{1}{U}{B}",
        &["Demon", "Illusion"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When you cast a spell, sacrifice this creature."),
    )
}
