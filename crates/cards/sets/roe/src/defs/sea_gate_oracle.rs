use crate::ids::SEA_GATE_ORACLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sea Gate Oracle: When this creature enters, look at the top two cards of your library. Put one of them into your hand and the other on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEA_GATE_ORACLE,
        "Sea Gate Oracle",
        "{2}{U}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(2),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
        .with_text("When this creature enters, look at the top two cards of your library. Put one of them into your hand and the other on the bottom of your library."),
    )
}
