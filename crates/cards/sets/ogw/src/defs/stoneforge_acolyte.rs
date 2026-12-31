use crate::ids::STONEFORGE_ACOLYTE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Stoneforge Acolyte: Cohort — {T}, Tap an untapped Ally you control: Look at the top four cards of your library. You may reveal an Equipment card from among them and put it into your hand. Put the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONEFORGE_ACOLYTE,
        "Stoneforge Acolyte",
        "{W}",
        &["Kor", "Artificer", "Ally"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::tap_matching(ObjectFilter::permanent()
                        .subtype("Ally")
                        .you_control()
                        .tapped(false)
                        .other(), 1),
            ],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library().subtype("Equipment"),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
        .with_text("Cohort — {T}, Tap an untapped Ally you control: Look at the top four cards of your library. You may reveal an Equipment card from among them and put it into your hand. Put the rest on the bottom of your library in any order."),
    )
}
