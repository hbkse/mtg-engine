use crate::helpers::*;
use crate::ids::EZURI_STALKER_OF_SPHERES;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};

// Ezuri, Stalker of Spheres: When Ezuri enters, you may pay {3}. If you do, proliferate twice.
// Whenever you proliferate, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EZURI_STALKER_OF_SPHERES,
        "Ezuri, Stalker of Spheres",
        "{2}{G}{U}",
        &["Phyrexian", "Elf", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{3}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::Repeat {
                    times: Amount::Fixed(2),
                    effect: Box::new(Effect::Proliferate),
                })),
                otherwise: None,
            },
        )
        .with_text("When Ezuri enters, you may pay {3}. If you do, proliferate twice."),
    )
    .with_ability(
        Ability::triggered(Trigger::proliferates(Who::You), vec![], Effect::draw(1))
            .with_text("Whenever you proliferate, draw a card."),
    )
}
