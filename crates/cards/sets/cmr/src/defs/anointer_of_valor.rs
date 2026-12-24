use crate::helpers::*;
use crate::ids::ANOINTER_OF_VALOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Anointer of Valor: Flying
// Whenever a creature attacks, you may pay {3}. When you do, put a +1/+1 counter on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANOINTER_OF_VALOR,
        "Anointer of Valor",
        "{5}{W}",
        &["Angel"],
        3,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{3}"),
                    life: 0,
                },
                // Rule 603.12: a reflexive trigger, about the same creature.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![],
                    effect: Box::new(plus_one_counter(Objects::Triggering)),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever a creature attacks, you may pay {3}. When you do, put a +1/+1 counter on that creature."),
    )
}
