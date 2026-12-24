use crate::helpers::*;
use crate::ids::RISING_POPULACE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Rising Populace: Whenever another creature or planeswalker you control dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RISING_POPULACE, "Rising Populace", "{2}{W}", &["Human"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::dies(creature_or_planeswalker().you_control().other()),
                vec![],
                plus_one(Objects::This, 1),
            )
            .with_text("Whenever another creature or planeswalker you control dies, put a +1/+1 counter on this creature."),
        )
}
