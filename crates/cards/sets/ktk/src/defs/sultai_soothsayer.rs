use crate::ids::SULTAI_SOOTHSAYER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Sultai Soothsayer: When this creature enters, look at the top four cards of your library. Put one of them into your hand and the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SULTAI_SOOTHSAYER, "Sultai Soothsayer", "{2}{B}{G}{U}", &["Snake", "Shaman"], 2, 5)
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(4),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::Graveyard,
            together: vec![],
        })
        .with_text("When this creature enters, look at the top four cards of your library. Put one of them into your hand and the rest into your graveyard."),
    )
}
