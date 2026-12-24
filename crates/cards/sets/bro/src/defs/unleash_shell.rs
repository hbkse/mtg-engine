use crate::helpers::*;
use crate::ids::UNLEASH_SHELL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Unleash Shell: Unleash Shell deals 5 damage to target creature or planeswalker and 2 damage to that permanent's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNLEASH_SHELL, "Unleash Shell", "{3}{R}{R}").spell(
        vec![TargetSpec::object(creature_or_planeswalker())],
        Effect::seq(vec![Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Target(0), Amount::Fixed(5)),
                (
                    DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    Amount::Fixed(2),
                ),
            ],
        )]),
    )
}
