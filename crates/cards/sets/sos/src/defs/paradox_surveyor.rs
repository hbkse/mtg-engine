use crate::ids::PARADOX_SURVEYOR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Paradox Surveyor: Reach
// When this creature enters, look at the top five cards of your library. You may reveal a land card or a card with {X} in its mana cost from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PARADOX_SURVEYOR, "Paradox Surveyor", "{G}{G/U}{U}", &["Elf", "Druid"], 3, 3)
        .with_keywords(&[Reach])
        .with_ability(
            Ability::when_enters(Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::card_in_library().with_type(Land),
                    ObjectFilter::card_in_library().x_in_mana_cost(),
                ]),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            })
            .with_text("When this creature enters, look at the top five cards of your library. You may reveal a land card or a card with {X} in its mana cost from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        )
}
