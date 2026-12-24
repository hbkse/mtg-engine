use crate::ids::SLASH_OF_TALONS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Slash of Talons: Slash of Talons deals 2 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SLASH_OF_TALONS, "Slash of Talons", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Fixed(2),
        },
    )
}
