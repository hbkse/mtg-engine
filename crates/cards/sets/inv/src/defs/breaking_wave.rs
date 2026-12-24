use crate::helpers::*;
use crate::ids::BREAKING_WAVE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Breaking Wave: You may cast this spell as though it had flash if you pay {2} more to cast it.
// Simultaneously untap all tapped creatures and tap all untapped creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BREAKING_WAVE, "Breaking Wave", "{2}{U}{U}")
        .with_ability(Ability::FlashIfPaying(cost("{2}")))
        .spell(
            vec![],
            Effect::TapAndUntap {
                tap: Objects::Matching(ObjectFilter::creature().tapped(false)),
                untap: Objects::Matching(ObjectFilter::creature().tapped(true)),
            },
        )
}
