use crate::ids::ASHIOKS_FORERUNNER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Ashiok's Forerunner: Flash
// When this creature enters, you may search your library and/or graveyard for a card named Ashiok, Sculptor of Fears, reveal it, and put it into your hand. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    let name = "Ashiok, Sculptor of Fears";
    CardDefinition::creature(
        ASHIOKS_FORERUNNER,
        "Ashiok's Forerunner",
        "{3}{U}{B}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::ChoiceOf(vec![
            Effect::search_library(
                ObjectFilter::card_in_library().named(name),
                1,
                CardDestination::Hand,
            ),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: ObjectFilter::card_in_graveyard().you_own().named(name),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]))
        .with_text("When this creature enters, you may search your library and/or graveyard for a card named Ashiok, Sculptor of Fears, reveal it, and put it into your hand. If you search your library this way, shuffle."),
    )
}
