use crate::helpers::*;
use crate::ids::SHINEN_OF_FLIGHTS_WINGS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Shinen of Flight's Wings: Flying
// Channel — {U}, Discard this card: Target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHINEN_OF_FLIGHTS_WINGS,
        "Shinen of Flight's Wings",
        "{4}{U}",
        &["Spirit"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(channel(
        "{U}",
        vec![TargetSpec::creature()],
        Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        "Channel — {U}, Discard this card: Target creature gains flying until end of turn.",
    ))
}
