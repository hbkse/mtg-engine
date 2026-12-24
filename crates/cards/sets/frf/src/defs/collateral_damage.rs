use crate::helpers::*;
use crate::ids::COLLATERAL_DAMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Collateral Damage: As an additional cost to cast this spell, sacrifice a creature.
// Collateral Damage deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COLLATERAL_DAMAGE, "Collateral Damage", "{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}
