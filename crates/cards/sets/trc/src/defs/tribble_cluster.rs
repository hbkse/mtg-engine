use crate::helpers::*;
use crate::ids::TRIBBLE_CLUSTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::turn::Step;

// Tribble Cluster: At the beginning of combat on your turn, put a +1/+1 counter on this creature.
// When this creature dies, create X 1/1 white Tribble creature tokens with "This token can't block," where X is this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRIBBLE_CLUSTER, "Tribble Cluster", "{2}{W}", &["Tribble"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("At the beginning of combat on your turn, put a +1/+1 counter on this creature."),
        )
        .with_ability(
            // Rule 603.10a: its power as it last existed on the battlefield.
            Ability::when_dies(Effect::create_tokens_for(
                PlayerRef::Controller,
                token("trc", token_ids::TRIBBLE),
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            ))
            .with_text("When this creature dies, create X 1/1 white Tribble creature tokens with \"This token can't block,\" where X is this creature's power."),
        )
}
