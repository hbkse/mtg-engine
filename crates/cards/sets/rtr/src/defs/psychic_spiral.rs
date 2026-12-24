use crate::ids::PSYCHIC_SPIRAL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Psychic Spiral: Shuffle all cards from your graveyard into your library. Target player mills that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PSYCHIC_SPIRAL, "Psychic Spiral", "{4}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                position: LibraryPosition::Shuffled,
            }
            .named("put away"),
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::named("put away"),
            },
        ]),
    )
}
