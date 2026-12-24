use crate::helpers::*;
use crate::ids::SPORESOWER_THALLID;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sporesower Thallid: At the beginning of your upkeep, put a spore counter on each Fungus you control.
// Remove three spore counters from this creature: Create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPORESOWER_THALLID,
        "Sporesower Thallid",
        "{2}{G}{G}",
        &["Fungus"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            // Rule 109.2: any Fungus permanent you control.
            put_counters(
                Objects::Matching(ObjectFilter::permanent().subtype("Fungus").you_control()),
                named("spore"),
                1,
            ),
        )
        .with_text("At the beginning of your upkeep, put a spore counter on each Fungus you control."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: named("spore"),
                count: 3,
            }],
            vec![],
            Effect::create_tokens(token("tsp", token_ids::SAPROLING), 1),
        )
        .with_text("Remove three spore counters from this creature: Create a 1/1 green Saproling creature token."),
    )
}
