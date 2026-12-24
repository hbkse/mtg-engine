use crate::ids::ZUKOS_OFFENSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Zuko's Offense: Zuko's Offense deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ZUKOS_OFFENSE, "Zuko's Offense", "{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
}
