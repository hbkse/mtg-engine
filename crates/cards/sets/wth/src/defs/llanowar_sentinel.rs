use crate::helpers::*;
use crate::ids::LLANOWAR_SENTINEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Llanowar Sentinel: When this creature enters, you may pay {1}{G}. If you do, search your library for a card named Llanowar Sentinel, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LLANOWAR_SENTINEL,
        "Llanowar Sentinel",
        "{2}{G}",
        &["Elf"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: cost("{1}{G}"),
                life: 0,
            },
            // Rule 701.23a: search, then shuffle.
            then: Some(Box::new(Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().named("Llanowar Sentinel"),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Battlefield,
            })),
            otherwise: None,
        })
        .with_text("When this creature enters, you may pay {1}{G}. If you do, search your library for a card named Llanowar Sentinel, put that card onto the battlefield, then shuffle."),
    )
}
