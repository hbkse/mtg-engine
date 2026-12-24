use crate::helpers::*;
use crate::ids::SUBWAY_TRAIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, ResolutionCost};

// Subway Train: When this Vehicle enters, you may pay {G}. If you do, search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SUBWAY_TRAIN, "Subway Train", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 1)
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{G}"),
                    life: 0,
                },
                then: Some(Box::new(search_basic_lands(1, CardDestination::Hand))),
                otherwise: None,
            })
            .with_text("When this Vehicle enters, you may pay {G}. If you do, search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(Ability::crew(2))
}
