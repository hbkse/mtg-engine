use crate::ids::KALASTRIA_NIGHTWATCH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Kalastria Nightwatch: Whenever you gain life, this creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KALASTRIA_NIGHTWATCH,
        "Kalastria Nightwatch",
        "{4}{B}",
        &["Vampire", "Warrior", "Ally"],
        4,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("Whenever you gain life, this creature gains flying until end of turn."),
    )
}
