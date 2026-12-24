use crate::ids::TALAS_LOOKOUT;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Talas Lookout: Flying
// When this creature dies, look at the top two cards of your library. Put one of them into your hand and the other into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TALAS_LOOKOUT,
        "Talas Lookout",
        "{2}{U}{U}",
        &["Human", "Pirate"],
        3,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(2),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        )
        .with_text("When this creature dies, look at the top two cards of your library. Put one of them into your hand and the other into your graveyard."),
    )
}
