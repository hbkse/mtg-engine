use crate::ids::VIGILANTE_JUSTICE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vigilante Justice: Whenever a Human you control enters, this enchantment deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VIGILANTE_JUSTICE, "Vigilante Justice", "{3}{R}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().subtype("Human")),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text(
            "Whenever a Human you control enters, this enchantment deals 1 damage to any target.",
        ),
    )
}
