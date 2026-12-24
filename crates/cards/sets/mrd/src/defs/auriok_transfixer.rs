use crate::helpers::*;
use crate::ids::AURIOK_TRANSFIXER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Auriok Transfixer: {W}, {T}: Tap target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AURIOK_TRANSFIXER,
        "Auriok Transfixer",
        "{W}",
        &["Human", "Scout"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::object(artifact())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{W}, {T}: Tap target artifact."),
    )
}
