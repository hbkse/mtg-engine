use crate::ids::COMMUNE_WITH_EVIL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Commune with Evil: Look at the top four cards of your library. Put one of them into your hand and the rest into your graveyard. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COMMUNE_WITH_EVIL, "Commune with Evil", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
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
            Effect::gain_life(3),
        ]),
    )
}
