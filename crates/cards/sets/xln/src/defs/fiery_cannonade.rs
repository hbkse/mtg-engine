use crate::ids::FIERY_CANNONADE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fiery Cannonade: Fiery Cannonade deals 2 damage to each non-Pirate creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIERY_CANNONADE, "Fiery Cannonade", "{2}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().not_subtype("Pirate")),
            amount: Amount::Fixed(2),
        },
    )
}
