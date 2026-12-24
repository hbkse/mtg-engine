use crate::ids::JUSTICE_STRIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Justice Strike: Target creature deals damage to itself equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JUSTICE_STRIKE, "Justice Strike", "{R}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::Target(0),
            to: DamageTo::Itself,
            amount: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            },
        },
    )
}
