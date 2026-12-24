use crate::helpers::*;
use crate::ids::UNLICENSED_DISINTEGRATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Unlicensed Disintegration: Destroy target creature. If you control an artifact, Unlicensed Disintegration deals 3 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        UNLICENSED_DISINTEGRATION,
        "Unlicensed Disintegration",
        "{1}{B}{R}",
    )
    .spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::when(
                control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 1),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    amount: Amount::Fixed(3),
                },
            ),
        ]),
    )
}
