use crate::helpers::*;
use crate::ids::OPHIOMANCER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Ophiomancer: At the beginning of each upkeep, if you control no Snakes, create a 1/1 black Snake creature token with deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OPHIOMANCER, "Ophiomancer", "{2}{B}", &["Human", "Shaman"], 2, 2)
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                you_control_no("Snake"),
                vec![],
                Effect::create_tokens(token("mh3", token_ids::SNAKE_1_1_BLACK), 1),
            )
            .with_text("At the beginning of each upkeep, if you control no Snakes, create a 1/1 black Snake creature token with deathtouch."),
        )
}
