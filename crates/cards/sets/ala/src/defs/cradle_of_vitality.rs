use crate::helpers::*;
use crate::ids::CRADLE_OF_VITALITY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Cradle of Vitality: Whenever you gain life, you may pay {1}{W}. If you do, put a +1/+1 counter on target creature for each 1 life you gained.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CRADLE_OF_VITALITY, "Cradle of Vitality", "{3}{W}").with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![TargetSpec::creature()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{W}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::EventAmount,
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever you gain life, you may pay {1}{W}. If you do, put a +1/+1 counter on target creature for each 1 life you gained."),
    )
}
