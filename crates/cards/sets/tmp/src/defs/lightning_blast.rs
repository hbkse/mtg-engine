use crate::ids::LIGHTNING_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Lightning Blast: Lightning Blast deals 4 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIGHTNING_BLAST, "Lightning Blast", "{3}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(4, 0))
}
