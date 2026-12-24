use crate::helpers::*;
use crate::ids::WELDING_SPARKS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Welding Sparks: Welding Sparks deals X damage to target creature, where X is 3 plus the number of artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WELDING_SPARKS, "Welding Sparks", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Plus(
                Box::new(count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                )),
                3,
            ),
        },
    )
}
