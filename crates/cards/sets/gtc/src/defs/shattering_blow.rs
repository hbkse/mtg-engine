use crate::ids::SHATTERING_BLOW;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shattering Blow: Exile target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHATTERING_BLOW, "Shattering Blow", "{1}{R/W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::exile(Objects::Target(0)),
    )
}
