use crate::ids::DEADLY_RIPOSTE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deadly Riposte: Deadly Riposte deals 3 damage to target tapped creature and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEADLY_RIPOSTE, "Deadly Riposte", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
        Effect::seq(vec![Effect::damage(3, 0), Effect::gain_life(2)]),
    )
}
