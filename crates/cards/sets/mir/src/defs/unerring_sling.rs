use crate::helpers::*;
use crate::ids::UNERRING_SLING;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Unerring Sling: {3}, {T}, Tap an untapped creature you control: This artifact deals damage equal to the tapped creature's power to target attacking or blocking creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(UNERRING_SLING, "Unerring Sling", "{3}").with_ability(
        Ability::activated(
            vec![
                mana("{3}"),
                Cost::Tap,
                Cost::tap_matching(creatures_you_control(), 1),
            ],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .in_combat()
                    .with_keyword(Keyword::Flying),
            )],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalPowerAsLastExisted,
                },
            },
        )
        .with_text("{3}, {T}, Tap an untapped creature you control: This artifact deals damage equal to the tapped creature's power to target attacking or blocking creature with flying."),
    )
}
