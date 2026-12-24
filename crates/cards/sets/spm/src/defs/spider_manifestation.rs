use crate::ids::SPIDER_MANIFESTATION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;

// Spider Manifestation: Reach
// {T}: Add {R} or {G}.
// Whenever you cast a spell with mana value 4 or greater, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_MANIFESTATION,
        "Spider Manifestation",
        "{1}{R/G}",
        &["Spider", "Avatar"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::tap_for_mana_of_choice(&[Red, Green]))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().min_mana_value(4)),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you cast a spell with mana value 4 or greater, untap this creature."),
    )
}
