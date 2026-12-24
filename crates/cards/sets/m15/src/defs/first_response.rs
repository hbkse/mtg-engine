use crate::helpers::*;
use crate::ids::FIRST_RESPONSE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::turn::Step;

// First Response: At the beginning of each upkeep, if you lost life last turn, create a 1/1 white Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FIRST_RESPONSE, "First Response", "{3}{W}").with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            Condition::Happened {
                event: EventFilter::life_lost(Who::You),
                window: Window::LastTurn,
            },
            vec![],
            Effect::create_tokens(token("m15", token_ids::SOLDIER_1_1_WHITE), 1),
        )
        .with_text("At the beginning of each upkeep, if you lost life last turn, create a 1/1 white Soldier creature token."),
    )
}
