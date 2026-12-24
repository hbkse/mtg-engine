use crate::helpers::*;
use crate::ids::TIBALTS_RAGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tibalt's Rager: When this creature dies, it deals 1 damage to any target.
// {1}{R}: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TIBALTS_RAGER, "Tibalt's Rager", "{1}{R}", &["Devil"], 1, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("When this creature dies, it deals 1 damage to any target."),
        )
        .with_ability(
            Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(2, 0))
                .with_text("{1}{R}: This creature gets +2/+0 until end of turn."),
        )
}
