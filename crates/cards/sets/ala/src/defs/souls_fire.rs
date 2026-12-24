use crate::ids::SOULS_FIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soul's Fire: Target creature you control deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOULS_FIRE, "Soul's Fire", "{2}{R}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().you_control()),
            TargetSpec::any_target().separate_word(),
        ],
        Effect::DealDamage {
            from: Objects::Target(0),
            to: DamageTo::Target(1),
            amount: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            },
        },
    )
}
