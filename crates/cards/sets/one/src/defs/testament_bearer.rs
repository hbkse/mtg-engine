use crate::ids::TESTAMENT_BEARER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Testament Bearer: When this creature dies, look at the top three cards of your library. Put one of them into your hand and the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TESTAMENT_BEARER,
        "Testament Bearer",
        "{3}{B}",
        &["Phyrexian", "Warrior"],
        4,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(3),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::Graveyard,
            together: vec![],
        })
        .with_text("When this creature dies, look at the top three cards of your library. Put one of them into your hand and the rest into your graveyard."),
    )
}
