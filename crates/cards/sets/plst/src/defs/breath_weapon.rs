use crate::ids::BREATH_WEAPON;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Breath Weapon: Breath Weapon deals 2 damage to each non-Dragon creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BREATH_WEAPON, "Breath Weapon", "{2}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().not_subtype("Dragon")),
            amount: Amount::Fixed(2),
        },
    )
}
