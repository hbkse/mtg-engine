use crate::ids::CHANDRAS_OUTRAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Chandra's Outrage: Chandra's Outrage deals 4 damage to target creature and 2 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHANDRAS_OUTRAGE, "Chandra's Outrage", "{2}{R}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Target(0), Amount::Fixed(4)),
                (
                    DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    Amount::Fixed(2),
                ),
            ],
        )]),
    )
}
