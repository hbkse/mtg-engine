use crate::ids::ORIM_SAMITE_HEALER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Orim, Samite Healer: {T}: Prevent the next 3 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORIM_SAMITE_HEALER,
        "Orim, Samite Healer",
        "{1}{W}{W}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(3)),
        )
        .with_text("{T}: Prevent the next 3 damage that would be dealt to any target this turn."),
    )
}
