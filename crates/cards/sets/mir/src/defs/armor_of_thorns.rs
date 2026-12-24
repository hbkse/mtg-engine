use crate::helpers::*;
use crate::ids::ARMOR_OF_THORNS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Armor of Thorns: You may cast this spell as though it had flash. If you cast it any time a sorcery couldn't have been cast, the controller of the permanent it becomes sacrifices it at the beginning of the next cleanup step.
// Enchant nonblack creature
// Enchanted creature gets +2/+2.
pub fn card() -> CardDefinition {
    flash_until_cleanup(CardDefinition::aura(
        ARMOR_OF_THORNS,
        "Armor of Thorns",
        "{1}{G}",
        ObjectFilter::creature().not_color(Color::Black),
    ))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
}
