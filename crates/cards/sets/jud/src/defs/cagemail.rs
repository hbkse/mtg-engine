use crate::ids::CAGEMAIL;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cagemail: Enchant creature
// Enchanted creature gets +2/+2 and can't attack.
pub fn card() -> CardDefinition {
    CardDefinition::aura(CAGEMAIL, "Cagemail", "{1}{W}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantAttack,
        }))
}
