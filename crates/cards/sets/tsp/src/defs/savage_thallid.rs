use crate::helpers::*;
use crate::ids::SAVAGE_THALLID;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Savage Thallid: At the beginning of your upkeep, put a spore counter on this creature.
// Remove three spore counters from this creature: Create a 1/1 green Saproling creature token.
// Sacrifice a Saproling: Regenerate target Fungus.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAVAGE_THALLID,
        "Savage Thallid",
        "{3}{G}{G}",
        &["Fungus"],
        5,
        2,
    )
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
            Effect::create_tokens(token("tsp", token_ids::SAPROLING), 1),
        )
        .with_text("Remove three spore counters from this creature: Create a 1/1 green Saproling creature token."),
    )
    .with_ability(
        Ability::activated(
            // Rule 109.2: any Saproling permanent; any Fungus permanent.
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Saproling").you_control(),
            )],
            vec![TargetSpec::object(ObjectFilter::permanent().subtype("Fungus"))],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("Sacrifice a Saproling: Regenerate target Fungus."),
    )
}
