use crate::ids::DR_PULASKI_CYNICAL_CLINICIAN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dr. Pulaski, Cynical Clinician: Seek out — Whenever you draw your second card each turn, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DR_PULASKI_CYNICAL_CLINICIAN,
        "Dr. Pulaski, Cynical Clinician",
        "{1}{W}",
        &["Human", "Doctor"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::gain_life(4),
        )
        .with_text("Seek out — Whenever you draw your second card each turn, you gain 4 life."),
    )
}
