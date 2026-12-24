use crate::helpers::*;
use crate::ids::WILDBORN_PRESERVER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;

// Wildborn Preserver: Flash. Reach. Whenever another non-Human creature you control enters, you may pay {X}. When you do, put X +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDBORN_PRESERVER,
        "Wildborn Preserver",
        "{1}{G}",
        &["Elf", "Archer"],
        2,
        2,
    )
    .with_keywords(&[Flash, Reach])
    .with_ability(Ability::triggered(
        Trigger::enters(creatures_you_control().other().not_subtype("Human")),
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: cost("{X}"),
                life: 0,
            },
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![],
                effect: Box::new(Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::X,
                }),
            })),
            otherwise: None,
        },
    ).with_text("Whenever another non-Human creature you control enters, you may pay {X}. When you do, put X +1/+1 counters on this creature."))
}
