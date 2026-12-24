use crate::ids::REALITY_RIPPLE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reality Ripple: Target artifact, creature, or land phases out. (While it's phased out, it's treated as though it doesn't exist. It phases in before its controller untaps during their next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(REALITY_RIPPLE, "Reality Ripple", "{1}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
            CardType::Artifact,
            CardType::Creature,
            CardType::Land,
        ]))],
        Effect::phase_out(Objects::Target(0)),
    )
}
