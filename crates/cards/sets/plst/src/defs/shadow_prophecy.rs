use crate::helpers::*;
use crate::ids::SHADOW_PROPHECY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Shadow Prophecy: Domain — Look at the top X cards of your library, where X is the number of basic land types among lands you control. Put up to two of them into your hand and the rest into your graveyard. You lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHADOW_PROPHECY, "Shadow Prophecy", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(domain()),
                filter: ObjectFilter::card_in_library(),
                min: 0,
                max: 2,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
            lose(2, PlayerRef::Controller),
        ]),
    )
}
