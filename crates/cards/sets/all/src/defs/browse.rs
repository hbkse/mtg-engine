use crate::helpers::*;
use crate::ids::BROWSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Browse: {2}{U}{U}: Look at the top five cards of your library, put one of them into your hand, and exile the rest.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BROWSE, "Browse", "{2}{U}{U}").with_ability(
        Ability::activated(
            vec![mana("{2}{U}{U}")],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Exile,
                together: vec![],
            },
        )
        .with_text("{2}{U}{U}: Look at the top five cards of your library, put one of them into your hand, and exile the rest."),
    )
}
