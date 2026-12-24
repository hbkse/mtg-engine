use crate::helpers::*;
use crate::ids::PEST_RESCUER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::turn::Step;

// Pest Rescuer: At the beginning of each upkeep, if you don't control a Pest creature token, create a 1/1 black and green Pest creature token with "When this token dies, you gain 1 life."
// If you would gain life, you gain that much life plus 1 instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PEST_RESCUER,
        "Pest Rescuer",
        "{2}{G}",
        &["Dryad", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            Condition::Not(Box::new(you_control_one(
                creatures_you_control().subtype("Pest").token(true),
            ))),
            vec![],
            Effect::create_tokens(
                token(
                    "soc",
                    token_ids::PEST_1_1_BLACK_GREEN_WHEN_THIS_CREATURE_DIES,
                ),
                1,
            ),
        )
        .with_text("At the beginning of each upkeep, if you don't control a Pest creature token, create a 1/1 black and green Pest creature token with \"When this token dies, you gain 1 life.\""),
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::life_gained(Who::You),
        instead: Instead::Plus(Amount::Fixed(1)),
    }))
}
