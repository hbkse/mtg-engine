use crate::ids::TIDAL_SURGE;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tidal Surge: Tap up to three target creatures without flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TIDAL_SURGE, "Tidal Surge", "{1}{U}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().without_keyword(Flying))
                .up_to(Amount::Fixed(3)),
        ],
        Effect::Tap(Objects::EachTarget),
    )
}
