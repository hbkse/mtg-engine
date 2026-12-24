use crate::ids::PUNCTURING_LIGHT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Puncturing Light: Destroy target attacking or blocking creature with power 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PUNCTURING_LIGHT, "Puncturing Light", "{1}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().in_combat().max_power(3),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
