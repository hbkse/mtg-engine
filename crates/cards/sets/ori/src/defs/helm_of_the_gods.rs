use crate::helpers::*;
use crate::ids::HELM_OF_THE_GODS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Helm of the Gods: Equipped creature gets +1/+1 for each enchantment you control.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    let enchantments = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .you_control(),
        )
    };
    CardDefinition::equipment(HELM_OF_THE_GODS, "Helm of the Gods", "{1}", "{1}").with_ability(
        Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: enchantments(),
            toughness: enchantments(),
        }),
    )
}
