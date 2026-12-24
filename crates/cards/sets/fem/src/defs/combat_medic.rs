use crate::helpers::*;
use crate::ids::COMBAT_MEDIC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Combat Medic: {1}{W}: Prevent the next 1 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COMBAT_MEDIC,
        "Combat Medic",
        "{2}{W}",
        &["Human", "Cleric", "Soldier"],
        0,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
        )
        .with_text(
            "{1}{W}: Prevent the next 1 damage that would be dealt to any target this turn.",
        ),
    )
}
