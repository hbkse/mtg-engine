use crate::ids::BRING_DOWN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bring Down: Assist (Another player can pay up to {3} of this spell's cost.)
// Destroy target creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BRING_DOWN, "Bring Down", "{3}{W}")
        .with_ability(Ability::assist())
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
            Effect::Destroy(Objects::Target(0)),
        )
}
