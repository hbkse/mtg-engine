use crate::helpers::*;
use crate::ids::GATES_ABLAZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gates Ablaze: Gates Ablaze deals X damage to each creature, where X is the number of Gates you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GATES_ABLAZE, "Gates Ablaze", "{2}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature()),
            amount: count(ObjectFilter::permanent().subtype("Gate").you_control()),
        },
    )
}
