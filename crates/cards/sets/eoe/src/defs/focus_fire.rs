use crate::helpers::*;
use crate::ids::FOCUS_FIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Focus Fire: Focus Fire deals X damage to target attacking or blocking creature, where X is 2 plus the number of creatures and/or Spacecraft you control.
pub fn card() -> CardDefinition {
    let yours = ObjectFilter::permanent().you_control().any_of(vec![
        ObjectFilter::creature(),
        ObjectFilter::permanent().subtype("Spacecraft"),
    ]);
    CardDefinition::instant(FOCUS_FIRE, "Focus Fire", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Plus(Box::new(count(yours)), 2),
        },
    )
}
