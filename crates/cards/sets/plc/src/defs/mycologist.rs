use crate::helpers::*;
use crate::ids::MYCOLOGIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mycologist: At the beginning of your upkeep, put a spore counter on this creature.
// Remove three spore counters from this creature: Create a 1/1 green Saproling creature token.
// Sacrifice a Saproling: You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYCOLOGIST, "Mycologist", "{1}{W}", &["Human", "Druid"], 0, 2)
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
                Effect::create_tokens(token("plc", token_ids::SAPROLING), 1),
            )
            .with_text("Remove three spore counters from this creature: Create a 1/1 green Saproling creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent().subtype("Saproling").you_control(),
                )],
                vec![],
                Effect::gain_life(2),
            )
            .with_text("Sacrifice a Saproling: You gain 2 life."),
        )
}
