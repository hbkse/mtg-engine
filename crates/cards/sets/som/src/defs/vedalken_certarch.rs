use crate::helpers::*;
use crate::ids::VEDALKEN_CERTARCH;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vedalken Certarch: Metalcraft — {T}: Tap target artifact, creature, or land. Activate only if you control three or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEDALKEN_CERTARCH,
        "Vedalken Certarch",
        "{U}",
        &["Vedalken", "Wizard"],
        1,
        1,
    )
    .with_ability(
        activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::permanent().with_type(CardType::Artifact),
                ObjectFilter::creature(),
                ObjectFilter::permanent().with_type(CardType::Land),
            ]))],
            Effect::Tap(Objects::Target(0)),
            false,
            false,
            Some(metalcraft()),
        )
        .with_text("Metalcraft — {T}: Tap target artifact, creature, or land. Activate only if you control three or more artifacts."),
    )
}
