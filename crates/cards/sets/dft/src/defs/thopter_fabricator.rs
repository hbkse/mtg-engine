use crate::helpers::*;
use crate::ids::THOPTER_FABRICATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;

// Thopter Fabricator: Flying
// Whenever you draw your second card each turn, create a 1/1 colorless Thopter artifact creature token with flying.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THOPTER_FABRICATOR, "Thopter Fabricator", "{2}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::On(EventFilter::drew(Who::You).nth(2)),
                vec![],
                Effect::create_tokens(token("dft", token_ids::THOPTER_1_1_COLORLESS), 1),
            )
            .with_text("Whenever you draw your second card each turn, create a 1/1 colorless Thopter artifact creature token with flying."),
        )
        .with_ability(Ability::crew(2))
}
