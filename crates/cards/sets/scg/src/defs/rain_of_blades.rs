use crate::ids::RAIN_OF_BLADES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rain of Blades: Rain of Blades deals 1 damage to each attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAIN_OF_BLADES, "Rain of Blades", "{W}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().attacking()),
            amount: Amount::Fixed(1),
        },
    )
}
