use crate::ids::DRAGONCLAW_STRIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dragonclaw Strike: Double the power and toughness of target creature you control until end of turn. Then it fights up to one target creature an opponent controls. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DRAGONCLAW_STRIKE, "Dragonclaw Strike", "{2/G}{2/U}{2/R}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature().opponent_controls().optional(),
        ],
        Effect::seq(vec![
            Effect::double_power_toughness(Objects::Target(0)),
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ]),
    )
}
