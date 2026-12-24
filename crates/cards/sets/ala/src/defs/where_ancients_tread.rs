use crate::helpers::*;
use crate::ids::WHERE_ANCIENTS_TREAD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Where Ancients Tread: Whenever a creature you control with power 5 or greater enters, you may have this enchantment deal 5 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WHERE_ANCIENTS_TREAD, "Where Ancients Tread", "{4}{R}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().min_power(5)),
            vec![TargetSpec::any_target()],
            // "You may ... target X" is a required target plus Optional.
            Effect::Optional {
                effect: Box::new(Effect::damage(5, 0)),
            },
        )
        .with_text("Whenever a creature you control with power 5 or greater enters, you may have this enchantment deal 5 damage to any target."),
    )
}
