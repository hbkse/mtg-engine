use crate::ids::CLERGY_EN_VEC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Clergy en-Vec: {T}: Prevent the next 1 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLERGY_EN_VEC,
        "Clergy en-Vec",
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
