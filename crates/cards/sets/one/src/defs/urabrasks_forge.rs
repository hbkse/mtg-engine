use crate::helpers::*;
use crate::ids::URABRASKS_FORGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::turn::Step;

// Urabrask's Forge: At the beginning of combat on your turn, put an oil counter on this artifact, then create an X/1 red Phyrexian Horror creature token with trample and haste, where X is the number of oil counters on this artifact. Sacrifice that token at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(URABRASKS_FORGE, "Urabrask's Forge", "{2}{R}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, oil(), 1),
                Effect::sized_tokens_pt(
                    token("one", token_ids::PHYREXIAN_HORROR_X_1_RED),
                    Amount::Fixed(1),
                    Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(oil()),
                    },
                    Amount::Fixed(1),
                ).named("created"),
                at_next_end_step(Effect::sacrifice(Objects::named("created"))),
            ]),
        )
        .with_text("At the beginning of combat on your turn, put an oil counter on this artifact, then create an X/1 red Phyrexian Horror creature token with trample and haste, where X is the number of oil counters on this artifact. Sacrifice that token at the beginning of the next end step."),
    )
}
