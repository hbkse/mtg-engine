use crate::helpers::*;
use crate::ids::SHORTCUT_TO_MUSHROOMS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Shortcut to Mushrooms: When this enchantment enters, the Ring tempts you.
// At the beginning of your end step, if a permanent you controlled left the battlefield this turn, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SHORTCUT_TO_MUSHROOMS, "Shortcut to Mushrooms", "{1}{G}")
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], Effect::ring_tempts_you())
                .with_text("When this enchantment enters, the Ring tempts you."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                revolt(),
                vec![TargetSpec::creature().you_control()],
                plus_one_counter(Objects::Target(0)),
            )
            .with_text("At the beginning of your end step, if a permanent you controlled left the battlefield this turn, put a +1/+1 counter on target creature you control."),
        )
}
