use crate::helpers::*;
use crate::ids::HEARTFIRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Heartfire: As an additional cost to cast this spell, sacrifice a creature or planeswalker.
// Heartfire deals 4 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEARTFIRE, "Heartfire", "{1}{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creature_or_planeswalker().you_control(),
        )))
        .spell(vec![TargetSpec::any_target()], Effect::damage(4, 0))
}
