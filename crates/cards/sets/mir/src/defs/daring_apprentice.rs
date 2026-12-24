use crate::ids::DARING_APPRENTICE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Daring Apprentice: {T}, Sacrifice this creature: Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARING_APPRENTICE,
        "Daring Apprentice",
        "{1}{U}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::spell()],
            Effect::counter(0),
        )
        .with_text("{T}, Sacrifice this creature: Counter target spell."),
    )
}
