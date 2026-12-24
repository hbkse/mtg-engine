use crate::ids::DRYAD_GREENSEEKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Dryad Greenseeker: {T}: Look at the top card of your library. If it's a land card, you may reveal it and put it into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRYAD_GREENSEEKER,
        "Dryad Greenseeker",
        "{1}{G}",
        &["Dryad"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(1),
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("{T}: Look at the top card of your library. If it's a land card, you may reveal it and put it into your hand."),
    )
}
