use crate::helpers::*;
use crate::ids::SOKENZAN_SMELTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Sokenzan Smelter: At the beginning of combat on your turn, you may pay {1} and sacrifice an artifact. If you do, create a 3/1 red Construct artifact creature token with haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOKENZAN_SMELTER,
        "Sokenzan Smelter",
        "{1}{R}",
        &["Goblin", "Artificer"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            // Rule 118.12: both parts together, or neither.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::ManaAndSacrifice {
                    mana: cost("{1}"),
                    filter: ObjectFilter::permanent().with_type(CardType::Artifact).you_control(),
                },
                then: Some(Box::new(Effect::create_tokens(
                    token("neo", token_ids::CONSTRUCT_3_1_RED),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may pay {1} and sacrifice an artifact. If you do, create a 3/1 red Construct artifact creature token with haste."),
    )
}
