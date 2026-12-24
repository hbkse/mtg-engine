use crate::helpers::*;
use crate::ids::DESCENDANT_OF_STORMS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};

// Descendant of Storms: Whenever this creature attacks, you may pay {1}{W}. If you do, it endures 1. (Put a +1/+1 counter on it or create a 1/1 white Spirit creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DESCENDANT_OF_STORMS,
        "Descendant of Storms",
        "{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{W}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::endure(Objects::This, Amount::Fixed(1)))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {1}{W}. If you do, it endures 1."),
    )
}
