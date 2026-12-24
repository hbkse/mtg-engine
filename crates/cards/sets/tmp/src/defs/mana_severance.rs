use crate::ids::MANA_SEVERANCE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Mana Severance: Search your library for any number of land cards, exile them, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MANA_SEVERANCE, "Mana Severance", "{1}{U}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::Library,
            filter: ObjectFilter::card_in_library().with_type(CardType::Land),
            min: 0,
            max: u32::MAX,
            destination: CardDestination::Exile,
            rest: RestDestination::ShuffleLibrary,
            together: vec![],
        },
    )
}
