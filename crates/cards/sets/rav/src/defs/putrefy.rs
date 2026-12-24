use crate::ids::PUTREFY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Putrefy: Destroy target artifact or creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PUTREFY, "Putrefy", "{1}{B}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_type(CardType::Artifact),
        )],
        Effect::destroy_no_regeneration(Objects::Target(0)),
    )
}
