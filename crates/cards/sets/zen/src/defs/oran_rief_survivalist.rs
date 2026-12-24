use crate::helpers::*;
use crate::ids::ORAN_RIEF_SURVIVALIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Oran-Rief Survivalist: Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORAN_RIEF_SURVIVALIST,
        "Oran-Rief Survivalist",
        "{1}{G}",
        &["Human", "Warrior", "Ally"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::plus_one_counters_on_self(1)),
            },
        )
        .with_text("Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on this creature."),
    )
}
