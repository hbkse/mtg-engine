use crate::ids::POLUKRANOS_WORLD_EATER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Polukranos, World Eater: {X}{X}{G}: Monstrosity X. (If this creature isn't monstrous, put X +1/+1 counters on it and it becomes monstrous.)
// When Polukranos becomes monstrous, it deals X damage divided as you choose among any number of target creatures your opponents control. Each of those creatures deals damage equal to its power to Polukranos.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POLUKRANOS_WORLD_EATER,
        "Polukranos, World Eater",
        "{2}{G}{G}",
        &["Hydra"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::monstrosity_x("{X}{X}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_monstrous(ObjectFilter::attached_self()),
            // Rules 601.2d / 603.3d: X is the monstrosity's X (701.37c).
            vec![TargetSpec::creature()
                .opponent_controls()
                .divided_amount(Amount::EventAmount)],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Listings,
                },
                Effect::DealDamage {
                    from: Objects::EachTarget,
                    to: DamageTo::Each(ObjectFilter::attached_self()),
                    amount: Amount::Quantity {
                        of: Objects::DamageSource,
                        what: Quantity::Power,
                    },
                },
            ]),
        )
        .with_text("When Polukranos becomes monstrous, it deals X damage divided as you choose among any number of target creatures your opponents control. Each of those creatures deals damage equal to its power to Polukranos."),
    )
}
