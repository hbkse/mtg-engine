use crate::helpers::*;
use crate::ids::THALLID;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Thallid: At the beginning of your upkeep, put a spore counter on this creature.
// Remove three spore counters from this creature: Create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THALLID, "Thallid", "{G}", &["Fungus"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                put_counters(Objects::This, named("spore"), 1),
            )
            .with_text("At the beginning of your upkeep, put a spore counter on this creature."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::RemoveCounters {
                    counter: named("spore"),
                    count: 3,
                }],
                vec![],
                Effect::create_tokens(token("tsb", token_ids::SAPROLING), 1),
            )
            .with_text("Remove three spore counters from this creature: Create a 1/1 green Saproling creature token."),
        )
}
