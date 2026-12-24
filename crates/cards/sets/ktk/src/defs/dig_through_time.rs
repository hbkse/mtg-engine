use crate::ids::DIG_THROUGH_TIME;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dig Through Time: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Look at the top seven cards of your library. Put two of them into your hand and the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIG_THROUGH_TIME, "Dig Through Time", "{6}{U}{U}")
        .with_keywords(&[Keyword::Delve])
        .spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(7),
                filter: ObjectFilter::card_in_library(),
                min: 2,
                max: 2,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
}
