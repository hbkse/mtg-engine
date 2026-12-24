use crate::ids::BARISHI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Barishi: When this creature dies, exile it, then shuffle all creature cards from your graveyard into your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BARISHI, "Barishi", "{2}{G}{G}", &["Elemental"], 4, 3).with_ability(
        Ability::when_dies(Effect::seq(vec![
            Effect::exile(Objects::This),
            Effect::PutIntoLibrary {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Creature),
                ),
                position: LibraryPosition::Shuffled,
            },
        ]))
        .with_text("When this creature dies, exile it, then shuffle all creature cards from your graveyard into your library."),
    )
}
