use crate::helpers::*;
use crate::ids::MISTHIOSS_FURY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Misthios's Fury: Misthios's Fury deals 3 damage to target creature. If you control an Equipment, Misthios's Fury also deals 2 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MISTHIOSS_FURY, "Misthios's Fury", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(3, 0),
            Effect::when(
                control_at_least(
                    ObjectFilter::permanent().subtype("Equipment").you_control(),
                    1,
                ),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    amount: Amount::Fixed(2),
                },
            ),
        ]),
    )
}
