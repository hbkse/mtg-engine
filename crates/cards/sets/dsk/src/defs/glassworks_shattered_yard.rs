use crate::helpers::*;
use crate::ids::GLASSWORKS_SHATTERED_YARD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Glassworks // Shattered Yard
// Glassworks: When you unlock this door, this Room deals 4 damage to target creature an opponent controls.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Shattered Yard: At the beginning of your end step, this Room deals 1 damage to each opponent.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = GLASSWORKS_SHATTERED_YARD;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Glassworks", "{2}{R}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![TargetSpec::creature().opponent_controls()],
                    mtg_engine_core::effect::Effect::damage(4, 0),
                )
                .with_text("When you unlock this door, this Room deals 4 damage to target creature an opponent controls."),
            ),
        CardDefinition::enchantment(id, "Shattered Yard", "{4}{R}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::your_end_step(),
                    vec![],
                    damage_each_opponent(1),
                )
                .with_text("At the beginning of your end step, this Room deals 1 damage to each opponent."),
            ),
    )
}
