use crate::helpers::creatures_you_control;
use crate::ids::NEIGHBORHOOD_GUARDIAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Neighborhood Guardian: Whenever another creature you control with power 2 or less enters, target creature you control gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NEIGHBORHOOD_GUARDIAN, "Neighborhood Guardian", "{1}{W}", &["Unicorn"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().other().max_power(2)),
                vec![TargetSpec::object(creatures_you_control())],
                Effect::pump(0, 1, 1),
            )
            .with_text("Whenever another creature you control with power 2 or less enters, target creature you control gets +1/+1 until end of turn."),
        )
}
