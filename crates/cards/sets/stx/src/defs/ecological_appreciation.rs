use crate::ids::ECOLOGICAL_APPRECIATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Together};

// Ecological Appreciation: Search your library and graveyard for up to four creature cards with different names that each have mana value X or less and reveal them. An opponent chooses two of those cards. Shuffle the chosen cards into your library and put the rest onto the battlefield. Exile Ecological Appreciation.
pub fn card() -> CardDefinition {
    let found = || ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("revealed"));
    CardDefinition::sorcery(
        ECOLOGICAL_APPRECIATION,
        "Ecological Appreciation",
        "{X}{2}{G}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            // Rules 701.23a / 701.20a: found and revealed; they stay where
            // they are for now.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Several(vec![CardSource::Library, CardSource::Graveyard]),
                filter: ObjectFilter::in_zone(FilterZone::Any)
                    .with_type(CardType::Creature)
                    .max_mana_value_amount(Amount::X),
                min: 0,
                max: 4,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![Together::DifferentNames],
            }
            .named("taken"),
            // Rule 701.20a.
            Effect::Reveal(Objects::named("taken")).named("revealed"),
            // Rule 608.2c: "those cards".
            Effect::ChosenBy {
                chooser: PlayerRef::EachOpponent,
                effect: Box::new(Effect::choose_objects(PlayerRef::EachOpponent, found(), 2)),
            }
            .named("chosen"),
            // Rule 701.24c: a chosen card already in the library stays there.
            Effect::PutIntoLibrary {
                what: Objects::named("chosen"),
                position: LibraryPosition::Shuffled,
            },
            Effect::put_onto_battlefield(Objects::Matching(
                found().other_than(Objects::named("chosen")),
            )),
            Effect::exile(Objects::This),
        ]),
    )
}
