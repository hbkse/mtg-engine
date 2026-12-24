use crate::ids::RAGE_THROWER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rage Thrower: Whenever another creature dies, this creature deals 2 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAGE_THROWER, "Rage Thrower", "{5}{R}", &["Human", "Shaman"], 4, 2).with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(2, 0),
        )
        .with_text("Whenever another creature dies, this creature deals 2 damage to target player or planeswalker."),
    )
}
