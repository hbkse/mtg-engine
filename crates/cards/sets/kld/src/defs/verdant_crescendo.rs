use crate::helpers::*;
use crate::ids::VERDANT_CRESCENDO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Verdant Crescendo: Search your library for a basic land card and put it onto the battlefield tapped. Search your library and graveyard for a card named Nissa, Nature's Artisan, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VERDANT_CRESCENDO, "Verdant Crescendo", "{3}{G}").spell(
        vec![],
        Effect::seq(vec![
            search_basic_lands(1, CardDestination::BattlefieldTapped).without_shuffle(),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Several(vec![CardSource::Library, CardSource::Graveyard]),
                filter: ObjectFilter::in_zone(FilterZone::Any).named("Nissa, Nature's Artisan"),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        ]),
    )
}
