use crate::ids::EXPANSION_ALGORITHM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Expansion Algorithm: Proliferate X times. (To proliferate, choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXPANSION_ALGORITHM, "Expansion Algorithm", "{X}{U}{U}").spell(
        vec![],
        Effect::Repeat {
            times: Amount::X,
            effect: Box::new(Effect::Proliferate),
        },
    )
}
