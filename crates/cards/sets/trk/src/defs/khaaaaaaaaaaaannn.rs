use crate::helpers::*;
use crate::ids::KHAAAAAAAAAAAANNN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Khaaaaaaaaaaaannn!: Khaaaaaaaaaaaannn! deals twice X damage to target creature. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KHAAAAAAAAAAAANNN, "Khaaaaaaaaaaaannn!", "{X}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Scaled(Box::new(Amount::X), 2),
            },
            exile_instead_of_dying(0),
        ]),
    )
}
