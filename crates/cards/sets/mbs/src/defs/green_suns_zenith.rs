use crate::ids::GREEN_SUNS_ZENITH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Green Sun's Zenith: Search your library for a green creature card with mana value X or less, put it onto the battlefield, then shuffle. Shuffle Green Sun's Zenith into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GREEN_SUNS_ZENITH, "Green Sun's Zenith", "{X}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::search_library(
                ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .color(Color::Green)
                    .max_mana_value_amount(Amount::X),
                1,
                CardDestination::Battlefield,
            ),
            // Rule 608.2n: the resolving spell is shuffled into its owner's
            // library instead of going to the graveyard.
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Shuffled,
            },
        ]),
    )
}
