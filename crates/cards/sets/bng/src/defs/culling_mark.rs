use crate::ids::CULLING_MARK;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Culling Mark: Target creature blocks this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CULLING_MARK, "Culling Mark", "{2}{G}").spell(
        vec![TargetSpec::creature()],
        // Rule 509.1c: a requirement for this turn's declaration.
        Effect::restrict(Objects::Target(0), Restriction::BlocksIfAble),
    )
}
