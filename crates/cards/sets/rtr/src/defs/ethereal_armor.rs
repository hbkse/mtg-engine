use crate::helpers::*;
use crate::ids::ETHEREAL_ARMOR;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Ethereal Armor: Enchant creature
// Enchanted creature gets +1/+1 for each enchantment you control and has first strike.
pub fn card() -> CardDefinition {
    let enchantments = count(
        ObjectFilter::permanent()
            .with_type(CardType::Enchantment)
            .you_control(),
    );
    CardDefinition::aura(
        ETHEREAL_ARMOR,
        "Ethereal Armor",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: enchantments.clone(),
        toughness: enchantments,
    }))
    .with_ability(Ability::grant(ObjectFilter::attached(), FirstStrike))
}
