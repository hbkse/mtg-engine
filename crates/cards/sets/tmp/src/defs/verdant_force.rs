use crate::helpers::*;
use crate::ids::VERDANT_FORCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Verdant Force: At the beginning of each upkeep, create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VERDANT_FORCE,
        "Verdant Force",
        "{5}{G}{G}{G}",
        &["Elemental"],
        7,
        7,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::create_tokens(token("m12", token_ids::SAPROLING), 1),
        )
        .with_text("At the beginning of each upkeep, create a 1/1 green Saproling creature token."),
    )
}
