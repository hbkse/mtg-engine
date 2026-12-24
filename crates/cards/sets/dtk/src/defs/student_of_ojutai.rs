use crate::helpers::*;
use crate::ids::STUDENT_OF_OJUTAI;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Student of Ojutai: Whenever you cast a noncreature spell, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STUDENT_OF_OJUTAI,
        "Student of Ojutai",
        "{3}{W}",
        &["Human", "Monk"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Whenever you cast a noncreature spell, you gain 2 life."),
    )
}
