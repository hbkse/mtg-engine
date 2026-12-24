use crate::helpers::*;
use crate::ids::VOLTAIC_KEY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Voltaic Key: {1}, {T}: Untap target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VOLTAIC_KEY, "Voltaic Key", "{1}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{1}, {T}: Untap target artifact."),
    )
}
