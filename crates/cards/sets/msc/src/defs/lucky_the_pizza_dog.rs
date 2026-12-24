use crate::helpers::*;
use crate::ids::LUCKY_THE_PIZZA_DOG;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Lucky the Pizza Dog: Whenever you cast a Cat, Dog, or Hero spell, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// At the beginning of each end step, if you gained life this turn, put a +1/+1 counter on Lucky.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LUCKY_THE_PIZZA_DOG, "Lucky the Pizza Dog", "{1}{G}", &["Dog"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(
                    ObjectFilter::spell()
                        .subtype("Cat")
                        .subtype("Dog")
                        .subtype("Hero"),
                ),
                vec![],
                Effect::create_tokens(token("msc", token_ids::FOOD), 1),
            )
            .with_text("Whenever you cast a Cat, Dog, or Hero spell, create a Food token."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                gained_life_this_turn(),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("At the beginning of each end step, if you gained life this turn, put a +1/+1 counter on Lucky."),
        )
}
