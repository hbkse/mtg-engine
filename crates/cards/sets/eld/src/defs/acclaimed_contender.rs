use crate::helpers::*;
use crate::ids::ACCLAIMED_CONTENDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Acclaimed Contender: When this creature enters, if you control another Knight, look at the top five cards of your library. You may reveal a Knight, Aura, Equipment, or legendary artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACCLAIMED_CONTENDER,
        "Acclaimed Contender",
        "{2}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(ObjectFilter::permanent().subtype("Knight").other(), 1),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::in_zone(FilterZone::Any).subtype("Knight"),
                    ObjectFilter::in_zone(FilterZone::Any).subtype("Aura"),
                    ObjectFilter::in_zone(FilterZone::Any).subtype("Equipment"),
                    ObjectFilter::in_zone(FilterZone::Any)
                        .with_type(CardType::Artifact)
                        .supertype(Supertype::Legendary),
                ]),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("When this creature enters, if you control another Knight, look at the top five cards of your library. You may reveal a Knight, Aura, Equipment, or legendary artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
