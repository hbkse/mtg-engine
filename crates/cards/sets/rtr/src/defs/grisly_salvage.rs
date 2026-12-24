use crate::ids::GRISLY_SALVAGE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Grisly Salvage: Reveal the top five cards of your library. You may put a creature or land card from among them into your hand. Put the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRISLY_SALVAGE, "Grisly Salvage", "{B}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::reveal_top(Amount::Fixed(5)),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library()
                    .any_type(&[CardType::Creature, CardType::Land]),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        ]),
    )
}
