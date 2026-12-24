use crate::ids::ASPHYXIATE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Asphyxiate: Destroy target untapped creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ASPHYXIATE, "Asphyxiate", "{1}{B}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().tapped(false))],
        Effect::Destroy(Objects::Target(0)),
    )
}
