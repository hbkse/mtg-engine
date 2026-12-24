use crate::helpers::*;
use crate::ids::FEED_THE_PACK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Feed the Pack: At the beginning of your end step, you may sacrifice a nontoken creature. If you do, create X 2/2 green Wolf creature tokens, where X is the sacrificed creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FEED_THE_PACK, "Feed the Pack", "{5}{G}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::creature().you_control().token(false),
                },
                // Rule 608.2h: its toughness as it last existed.
                then: Some(Box::new(Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("dka", token_ids::WOLF_2_2_GREEN),
                    Amount::Quantity {
                        of: Objects::named("paid"),
                        what: Quantity::Toughness,
                    },
                ))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, you may sacrifice a nontoken creature. If you do, create X 2/2 green Wolf creature tokens, where X is the sacrificed creature's toughness."),
    )
}
