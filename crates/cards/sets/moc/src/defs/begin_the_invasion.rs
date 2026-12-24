use crate::ids::BEGIN_THE_INVASION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, Together};

// Begin the Invasion: Search your library for up to X battle cards with different names, put them onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        BEGIN_THE_INVASION,
        "Begin the Invasion",
        "{X}{W}{U}{B}{R}{G}",
    )
    .spell(
        vec![],
        Effect::Search {
            shuffle: true,
            filter: ObjectFilter::card_in_library().with_type(CardType::Battle),
            max: Amount::X,
            together: vec![Together::DifferentNames],
            destination: CardDestination::Battlefield,
        },
    )
}
