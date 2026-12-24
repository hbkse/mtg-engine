use crate::helpers::*;
use crate::ids::BOUGHSIDE_WANDERERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::FilterZone;

// Boughside Wanderers: When this creature enters, look at the top four cards of your library. You may reveal a permanent card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOUGHSIDE_WANDERERS,
        "Boughside Wanderers",
        "{4}{G}{G}",
        &["Elf", "Scout"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(4),
            filter: permanent_card(FilterZone::Library),
            min: 0,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        })
        .with_text("When this creature enters, look at the top four cards of your library. You may reveal a permanent card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::pump_self(2, 2)).with_text(
            "Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.",
        ),
    )
}
