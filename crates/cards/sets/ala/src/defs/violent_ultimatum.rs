use crate::ids::VIOLENT_ULTIMATUM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Violent Ultimatum: Destroy three target permanents.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        VIOLENT_ULTIMATUM,
        "Violent Ultimatum",
        "{B}{B}{R}{R}{R}{G}{G}",
    )
    .spell(
        vec![TargetSpec::object(ObjectFilter::permanent()).exactly(Amount::Fixed(3))],
        Effect::Destroy(Objects::EachTarget),
    )
}
