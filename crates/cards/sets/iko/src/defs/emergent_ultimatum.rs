use crate::ids::EMERGENT_ULTIMATUM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Emergent Ultimatum: Search your library for up to three monocolored cards with different names and exile them. An opponent chooses one of those cards. Shuffle that card into your library. You may cast the other cards without paying their mana costs. Exile Emergent Ultimatum.
pub fn card() -> CardDefinition {
    let found = || ObjectFilter::card_in_exile().among(Objects::named("found"));
    CardDefinition::sorcery(
        EMERGENT_ULTIMATUM,
        "Emergent Ultimatum",
        "{B}{B}{G}{G}{G}{U}{U}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::Search {
                filter: ObjectFilter::card_in_library().monocolored(),
                max: Amount::Fixed(3),
                together: vec![Together::DifferentNames],
                destination: CardDestination::Exile,
                shuffle: false,
            }
            .named("found"),
            Effect::ChooseObjects {
                chooser: PlayerRef::EachOpponent,
                filter: found(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::PutIntoLibrary {
                what: Objects::named("chosen"),
                position: LibraryPosition::Top,
            },
            Effect::Shuffle {
                player: PlayerRef::Controller,
            },
            Effect::cast_any_number(Objects::Matching(found()), true),
            Effect::exile(Objects::This),
        ]),
    )
}
