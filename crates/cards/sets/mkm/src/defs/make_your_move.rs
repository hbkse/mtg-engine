use crate::ids::MAKE_YOUR_MOVE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Make Your Move: Destroy target artifact, enchantment, or creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAKE_YOUR_MOVE, "Make Your Move", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().with_type(Artifact),
            ObjectFilter::permanent().with_type(Enchantment),
            ObjectFilter::creature().min_power(4),
        ]))],
        Effect::Destroy(Objects::Target(0)),
    )
}
