use crate::ids::FORBIDDEN_ALCHEMY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Forbidden Alchemy: Look at the top four cards of your library. Put one of them into your hand and the rest into your graveyard.
// Flashback {6}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORBIDDEN_ALCHEMY, "Forbidden Alchemy", "{2}{U}")
        .with_ability(Ability::flashback("{6}{B}"))
        .spell(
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
}
