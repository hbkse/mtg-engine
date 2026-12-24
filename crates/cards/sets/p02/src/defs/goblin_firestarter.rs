use crate::helpers::*;
use crate::ids::GOBLIN_FIRESTARTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Goblin Firestarter: Sacrifice this creature: It deals 1 damage to any target. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_FIRESTARTER, "Goblin Firestarter", "{R}", &["Goblin"], 1, 1).with_ability(before_attackers_on_your_turn(Ability::activated(vec![Cost::SacrificeThis], vec![TargetSpec::any_target()], Effect::damage(1, 0))).with_text("Sacrifice this creature: It deals 1 damage to any target. Activate only during your turn, before attackers are declared."))
}
