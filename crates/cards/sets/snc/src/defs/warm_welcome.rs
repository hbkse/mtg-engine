use crate::helpers::*;
use crate::ids::WARM_WELCOME;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Warm Welcome: Look at the top five cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order. Create a 1/1 green and white Citizen creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WARM_WELCOME, "Warm Welcome", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
            Effect::create_tokens(token("snc", token_ids::CITIZEN_1_1_WHITE_GREEN), 1),
        ]),
    )
}
