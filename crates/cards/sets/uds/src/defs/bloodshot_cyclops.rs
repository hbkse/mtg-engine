use crate::ids::BLOODSHOT_CYCLOPS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bloodshot Cyclops: {T}, Sacrifice a creature: This creature deals damage equal to the sacrificed creature's power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODSHOT_CYCLOPS,
        "Bloodshot Cyclops",
        "{5}{R}",
        &["Cyclops", "Giant"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeMatching(ObjectFilter::creature())],
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("{T}, Sacrifice a creature: This creature deals damage equal to the sacrificed creature's power to any target."),
    )
}
