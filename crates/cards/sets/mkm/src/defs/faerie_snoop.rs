use crate::ids::FAERIE_SNOOP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Faerie Snoop: Flying
// Disguise {1}{U/B}{U/B} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// When this creature is turned face up, look at the top two cards of your library. Put one into your hand and the other into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAERIE_SNOOP,
        "Faerie Snoop",
        "{1}{U}{B}",
        &["Faerie", "Detective"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::disguise("{1}{U/B}{U/B}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(2),
                filter: ObjectFilter::in_zone(FilterZone::Library),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        )
        .with_text("When this creature is turned face up, look at the top two cards of your library. Put one into your hand and the other into your graveyard."),
    )
}
