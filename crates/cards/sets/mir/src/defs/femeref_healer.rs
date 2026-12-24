use crate::ids::FEMEREF_HEALER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Femeref Healer: {T}: Prevent the next 1 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEMEREF_HEALER,
        "Femeref Healer",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
        )
        .with_text("{T}: Prevent the next 1 damage that would be dealt to any target this turn."),
    )
}
