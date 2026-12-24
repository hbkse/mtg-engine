use crate::ids::GIFT_OF_PERFECTION;
use mtg_engine_core::Name;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, Effect, LibraryPosition, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Gift of Perfection: Each opponent reveals cards from the top of their library until they reveal a creature card. Assimilate one of the creature cards revealed this way. Then each opponent puts the other cards they revealed this way on the bottom of their library in a random order. (To assimilate a card, put it onto the battlefield under your control with a +1/+1 counter. It's a Borg artifact creature and loses all other creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GIFT_OF_PERFECTION, "Gift of Perfection", "{4}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::RevealUntil {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::in_zone(FilterZone::Library).with_type(CardType::Creature),
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                count: None,
                choose: None,
            }
            .named("creature card"),
            // Rule 701.72b. One opponent reveals at most one creature card.
            Effect::assimilate_card(Objects::named("creature card")),
            Effect::PutIntoLibrary {
                what: Objects::Matching(
                    ObjectFilter::card_in_library()
                        .among(Objects::Called(Name::ALL_REVEALED))
                        .other_than(Objects::named("creature card")),
                ),
                position: LibraryPosition::BottomInRandomOrder,
            },
        ]),
    )
}
