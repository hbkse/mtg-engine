use crate::helpers::*;
use crate::ids::SCALDING_DEVIL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scalding Devil: {2}{R}: This creature deals 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCALDING_DEVIL, "Scalding Devil", "{1}{R}", &["Devil"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}")],
                vec![TargetSpec::player_or_planeswalker()],
                Effect::damage(1, 0),
            )
            .with_text("{2}{R}: This creature deals 1 damage to target player or planeswalker."),
        )
}
