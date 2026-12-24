use crate::ids::RANGERS_FIREBRAND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Ranger's Firebrand: Ranger's Firebrand deals 2 damage to any target. The Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RANGERS_FIREBRAND, "Ranger's Firebrand", "{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![Effect::damage(2, 0), Effect::ring_tempts_you()]),
    )
}
