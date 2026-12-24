use crate::ids::SEARING_TOUCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Searing Touch: Buyback {4} (You may pay an additional {4} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Searing Touch deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEARING_TOUCH, "Searing Touch", "{R}")
        .with_ability(Ability::buyback("{4}"))
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
}
