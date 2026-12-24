use crate::helpers::*;
use crate::ids::DREAMPOD_DRUID;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Dreampod Druid: At the beginning of each upkeep, if this creature is enchanted, create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAMPOD_DRUID,
        "Dreampod Druid",
        "{1}{G}",
        &["Human", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().enchanted(true),
            },
            vec![],
            Effect::create_tokens(token("pc2", token_ids::SAPROLING), 1),
        )
        .with_text("At the beginning of each upkeep, if this creature is enchanted, create a 1/1 green Saproling creature token."),
    )
}
