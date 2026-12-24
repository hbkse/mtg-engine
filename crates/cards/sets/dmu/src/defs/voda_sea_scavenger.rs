use crate::helpers::*;
use crate::ids::VODA_SEA_SCAVENGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Voda Sea Scavenger: Domain — When this creature enters, look at the top X cards of your library, where X is the number of basic land types among lands you control. You may put one of those cards on top of your library. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VODA_SEA_SCAVENGER,
        "Voda Sea Scavenger",
        "{2}{U}",
        &["Merfolk", "Rogue"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibraryAmount(domain()),
            filter: ObjectFilter::card_in_library(),
            min: 0,
            max: 1,
            destination: CardDestination::TopOfLibrary,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        })
        .with_text("Domain — When this creature enters, look at the top X cards of your library, where X is the number of basic land types among lands you control. You may put one of those cards on top of your library. Put the rest on the bottom of your library in a random order."),
    )
}
