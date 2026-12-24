use crate::helpers::*;
use crate::ids::TEMPEST_TECHNIQUE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Tempest Technique: Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies. Copies become tokens.)
// Enchant creature you control
// Enchanted creature gets +1/+1 for each enchantment you control.
pub fn card() -> CardDefinition {
    let enchantments = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .you_control(),
        )
    };
    CardDefinition::aura(
        TEMPEST_TECHNIQUE,
        "Tempest Technique",
        "{3}{W}",
        creatures_you_control(),
    )
    .with_ability(Ability::storm())
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: enchantments(),
        toughness: enchantments(),
    }))
}
