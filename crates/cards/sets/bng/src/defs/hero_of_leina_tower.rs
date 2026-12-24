use crate::helpers::*;
use crate::ids::HERO_OF_LEINA_TOWER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Hero of Leina Tower: Heroic — Whenever you cast a spell that targets this creature, you may pay {X}. If you do, put X +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERO_OF_LEINA_TOWER,
        "Hero of Leina Tower",
        "{G}",
        &["Human", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{X}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::X,
                })),
                otherwise: None,
            },
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, you may pay {X}. If you do, put X +1/+1 counters on this creature."),
    )
}
