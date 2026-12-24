use crate::helpers::*;
use crate::ids::NIMANA_SELL_SWORD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Nimana Sell-Sword: Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIMANA_SELL_SWORD,
        "Nimana Sell-Sword",
        "{3}{B}",
        &["Human", "Warrior", "Ally"],
        2,
        2,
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
