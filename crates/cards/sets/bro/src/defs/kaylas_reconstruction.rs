use crate::ids::KAYLAS_RECONSTRUCTION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Together};

// Kayla's Reconstruction: Look at the top seven cards of your library. Put up to X artifact and/or creature cards with mana value 3 or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        KAYLAS_RECONSTRUCTION,
        "Kayla's Reconstruction",
        "{X}{W}{W}{W}",
    )
    .spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(7),
            filter: ObjectFilter::card_in_library()
                .with_type(CardType::Artifact)
                .with_type(CardType::Creature)
                .max_mana_value(3),
            min: 0,
            max: u32::MAX,
            destination: CardDestination::Battlefield,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![Together::AtMost(Amount::X)],
        },
    )
}
