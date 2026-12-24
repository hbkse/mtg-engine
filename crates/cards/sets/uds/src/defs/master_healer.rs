use crate::ids::MASTER_HEALER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Master Healer: {T}: Prevent the next 4 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_HEALER,
        "Master Healer",
        "{4}{W}",
        &["Human", "Cleric"],
        1,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(4)),
        )
        .with_text("{T}: Prevent the next 4 damage that would be dealt to any target this turn."),
    )
}
