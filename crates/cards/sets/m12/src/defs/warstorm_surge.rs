use crate::helpers::*;
use crate::ids::WARSTORM_SURGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Warstorm Surge: Whenever a creature you control enters, it deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WARSTORM_SURGE, "Warstorm Surge", "{5}{R}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control()),
            vec![TargetSpec::any_target()],
            // The creature that entered is the source of the damage.
            Effect::DealDamage {
                from: Objects::Triggering,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("Whenever a creature you control enters, it deals damage equal to its power to any target."),
    )
}
