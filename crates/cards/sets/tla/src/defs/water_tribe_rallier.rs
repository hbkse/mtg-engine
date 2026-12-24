use crate::ids::WATER_TRIBE_RALLIER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Water Tribe Rallier: Waterbend {5}: Look at the top four cards of your library. You may reveal a creature card with power 3 or less from among them and put it into your hand. Put the rest on the bottom of your library in a random order. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATER_TRIBE_RALLIER,
        "Water Tribe Rallier",
        "{1}{W}",
        &["Human", "Soldier", "Ally"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::waterbend("{5}")],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .max_power(3),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("Waterbend {5}: Look at the top four cards of your library. You may reveal a creature card with power 3 or less from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
