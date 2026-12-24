use crate::ids::GINTAK_CHARGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Gin'tak Charge: Gin'tak Charge deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GINTAK_CHARGE, "Gin'tak Charge", "{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
}
