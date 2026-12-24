use crate::ids::MULCH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Mulch: Reveal the top four cards of your library. Put all land cards revealed this way into your hand and the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MULCH, "Mulch", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(4)),
            }),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        ]),
    )
}
