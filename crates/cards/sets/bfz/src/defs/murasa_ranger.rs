use crate::helpers::*;
use crate::ids::MURASA_RANGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;

// Murasa Ranger: Landfall — Whenever a land you control enters, you may pay {3}{G}. If you do, put two +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MURASA_RANGER,
        "Murasa Ranger",
        "{3}{G}",
        &["Human", "Warrior", "Ranger"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{3}{G}"),
                    life: 0,
                },
                then: Some(Box::new(put_counters(
                    Objects::This,
                    CounterKind::PlusOnePlusOne,
                    2,
                ))),
                otherwise: None,
            },
        )
        .with_text("Landfall — Whenever a land you control enters, you may pay {3}{G}. If you do, put two +1/+1 counters on this creature."),
    )
}
