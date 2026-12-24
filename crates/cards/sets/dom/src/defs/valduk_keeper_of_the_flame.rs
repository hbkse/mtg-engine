use crate::helpers::*;
use crate::ids::VALDUK_KEEPER_OF_THE_FLAME;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Valduk, Keeper of the Flame: At the beginning of combat on your turn, for each Aura and Equipment attached to Valduk, create a 3/1 red Elemental creature token with trample and haste. Exile those tokens at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALDUK_KEEPER_OF_THE_FLAME,
        "Valduk, Keeper of the Flame",
        "{2}{R}",
        &["Human", "Shaman"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("dom", token_ids::ELEMENTAL_3_1_RED_TRAMPLE_HASTE),
                    // Rule 608.2h: as it last existed if it has left
                    // (ruling: the Auras and Equipment last attached).
                    Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::AttachedWhenItLeft(
                            ObjectFilter::permanent().subtype("Aura").subtype("Equipment"),
                        ),
                    },
                ).named("created"),
                // Rules 603.7c / 400.7: the tokens just created.
                at_next_end_step(Effect::exile(Objects::named("created"))),
            ]),
        )
        .with_text("At the beginning of combat on your turn, for each Aura and Equipment attached to Valduk, create a 3/1 red Elemental creature token with trample and haste. Exile those tokens at the beginning of the next end step."),
    )
}
