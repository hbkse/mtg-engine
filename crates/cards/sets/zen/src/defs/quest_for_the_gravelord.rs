use crate::helpers::*;
use crate::ids::QUEST_FOR_THE_GRAVELORD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Quest for the Gravelord: Whenever a creature dies, you may put a quest counter on this enchantment.
// Remove three quest counters from this enchantment and sacrifice it: Create a 5/5 black Zombie Giant creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(QUEST_FOR_THE_GRAVELORD, "Quest for the Gravelord", "{B}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature()),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, named("quest"), 1)),
                },
            )
            .with_text("Whenever a creature dies, you may put a quest counter on this enchantment."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::RemoveCounters {
                        counter: named("quest"),
                        count: 3,
                    },
                    Cost::SacrificeThis,
                ],
                vec![],
                Effect::create_tokens(token("zen", token_ids::ZOMBIE_GIANT), 1),
            )
            .with_text("Remove three quest counters from this enchantment and sacrifice it: Create a 5/5 black Zombie Giant creature token."),
        )
}
