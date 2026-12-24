use crate::helpers::*;
use crate::ids::PICTURES_OF_SPIDER_MAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Pictures of Spider-Man: When this artifact enters, look at the top five cards of your library. You may reveal up to two creature cards from among them and put them into your hand. Put the rest on the bottom of your library in a random order.
// {1}, {T}, Sacrifice this artifact: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PICTURES_OF_SPIDER_MAN, "Pictures of Spider-Man", "{2}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(5),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    min: 0,
                    max: 2,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("When this artifact enters, look at the top five cards of your library. You may reveal up to two creature cards from among them and put them into your hand. Put the rest on the bottom of your library in a random order."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::create_tokens(token("spm", token_ids::TREASURE), 1),
            )
            .with_text("{1}, {T}, Sacrifice this artifact: Create a Treasure token."),
        )
}
