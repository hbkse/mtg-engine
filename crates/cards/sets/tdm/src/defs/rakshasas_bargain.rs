use crate::ids::RAKSHASAS_BARGAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Rakshasa's Bargain: Look at the top four cards of your library. Put two of them into your hand and the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAKSHASAS_BARGAIN, "Rakshasa's Bargain", "{2/B}{2/G}{2/U}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(4),
            filter: ObjectFilter::card_in_library(),
            min: 2,
            max: 2,
            destination: CardDestination::Hand,
            rest: RestDestination::Graveyard,
            together: vec![],
        },
    )
}
