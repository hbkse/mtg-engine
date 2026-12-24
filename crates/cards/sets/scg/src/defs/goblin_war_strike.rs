use crate::helpers::*;
use crate::ids::GOBLIN_WAR_STRIKE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Goblin War Strike: Goblin War Strike deals damage to target player or planeswalker equal to the number of Goblins you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GOBLIN_WAR_STRIKE, "Goblin War Strike", "{R}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(of_type("Goblin").you_control()),
        },
    )
}
