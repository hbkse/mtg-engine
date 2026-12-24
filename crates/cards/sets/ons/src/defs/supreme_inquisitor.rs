use crate::helpers::*;
use crate::ids::SUPREME_INQUISITOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Supreme Inquisitor: Tap five untapped Wizards you control: Search target player's library for up to five cards and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUPREME_INQUISITOR,
        "Supreme Inquisitor",
        "{3}{U}{U}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(of_type("Wizard").you_control(), 5)],
            vec![TargetSpec::player()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::LibraryOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_library(),
                min: 0,
                max: 5,
                destination: CardDestination::Exile,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        )
        .with_text("Tap five untapped Wizards you control: Search target player's library for up to five cards and exile them. Then that player shuffles."),
    )
}
