use crate::helpers::*;
use crate::ids::PACKSONG_PUP;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Packsong Pup: At the beginning of combat on your turn, if you control another Wolf or Werewolf, put a +1/+1 counter on this creature.
// When this creature dies, you gain life equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PACKSONG_PUP, "Packsong Pup", "{1}{G}", &["Wolf"], 1, 1)
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                control_at_least(ObjectFilter::permanent().subtype("Wolf").subtype("Werewolf").you_control().other(), 1),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("At the beginning of combat on your turn, if you control another Wolf or Werewolf, put a +1/+1 counter on this creature."),
        )
        .with_ability(
            Ability::when_dies(Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            })
            .with_text("When this creature dies, you gain life equal to its power."),
        )
}
