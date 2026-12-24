use crate::ids::VIGEAN_INTUITION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Vigean Intuition: Choose a card type, then reveal the top four cards of your library. Put all cards of the chosen type revealed this way into your hand and the rest into your graveyard. (Artifact, battle, creature, enchantment, instant, kindred, land, planeswalker, and sorcery are card types.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(VIGEAN_INTUITION, "Vigean Intuition", "{3}{G}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCardType,
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(4)),
            }),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library().chosen_card_type(),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        ]),
    )
}
