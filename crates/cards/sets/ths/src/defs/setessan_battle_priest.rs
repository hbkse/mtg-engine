use crate::ids::SETESSAN_BATTLE_PRIEST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Setessan Battle Priest: Heroic — Whenever you cast a spell that targets this creature, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SETESSAN_BATTLE_PRIEST,
        "Setessan Battle Priest",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            Effect::gain_life(2),
        )
        .with_text(
            "Heroic — Whenever you cast a spell that targets this creature, you gain 2 life.",
        ),
    )
}
