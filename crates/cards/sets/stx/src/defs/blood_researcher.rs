use crate::helpers::*;
use crate::ids::BLOOD_RESEARCHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Blood Researcher: Menace
// Whenever you gain life, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOD_RESEARCHER,
        "Blood Researcher",
        "{1}{B}{G}",
        &["Vampire", "Druid"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on this creature."),
    )
}
