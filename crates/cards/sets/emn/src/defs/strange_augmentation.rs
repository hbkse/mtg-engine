use crate::helpers::*;
use crate::ids::STRANGE_AUGMENTATION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Strange Augmentation: Enchant creature
// Enchanted creature gets +1/+1.
// Delirium — Enchanted creature gets an additional +2/+2 as long as there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        STRANGE_AUGMENTATION,
        "Strange Augmentation",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(self_static(
        delirium(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
}
