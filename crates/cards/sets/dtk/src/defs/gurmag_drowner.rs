use crate::ids::GURMAG_DROWNER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gurmag Drowner: Exploit (When this creature enters, you may sacrifice a creature.)
// When this creature exploits a creature, look at the top four cards of your library. Put one of them into your hand and the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GURMAG_DROWNER, "Gurmag Drowner", "{3}{U}", &["Snake", "Wizard"], 2, 4)

    .with_ability(Ability::exploit())
    .with_ability(
        Ability::triggered(
            Trigger::exploits(ObjectFilter::creature()),
            vec![],
            Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::TopOfLibrary(4),
        filter: ObjectFilter::card_in_library(),
        min: 1,
        max: 1,
        destination: CardDestination::Hand,
        rest: RestDestination::Graveyard,
        together: vec![],
    },
        )
        .with_text("When this creature exploits a creature, look at the top four cards of your library. Put one of them into your hand and the rest into your graveyard."),
    )
}
