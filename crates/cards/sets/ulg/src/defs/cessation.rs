use crate::helpers::*;
use crate::ids::CESSATION;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cessation: Enchant creature
// Enchanted creature can't attack.
// When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(CESSATION, "Cessation", "{2}{W}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantAttack,
        }))
        .with_ability(aura_returns_to_hand())
}
