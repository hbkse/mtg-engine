use crate::helpers::*;
use crate::ids::GUARDIAN_KIRIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Guardian Kirin: Flying
// Whenever another creature you control dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUARDIAN_KIRIN, "Guardian Kirin", "{3}{W}", &["Kirin"], 2, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().other()),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text(
                "Whenever another creature you control dies, put a +1/+1 counter on this creature.",
            ),
        )
}
