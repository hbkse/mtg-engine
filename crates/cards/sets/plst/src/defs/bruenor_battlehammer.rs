use crate::helpers::*;
use crate::ids::BRUENOR_BATTLEHAMMER;
use mtg_engine_core::ability::{Ability, KeywordAbility, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Bruenor Battlehammer: Each creature you control gets +2/+0 for each Equipment attached to it.
// You may pay {0} rather than pay the equip cost of the first equip ability you activate each turn.
pub fn card() -> CardDefinition {
    let equipment = ObjectFilter::permanent()
        .subtype("Equipment")
        .attached_to(ObjectFilter::creature().affected());
    CardDefinition::creature(
        BRUENOR_BATTLEHAMMER,
        "Bruenor Battlehammer",
        "{2}{R}{W}",
        &["Dwarf", "Warrior"],
        5,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control(),
        power: Amount::Scaled(Box::new(count(equipment)), 2),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(Ability::Static(
        StaticAbility::alternative_activation_cost(KeywordAbility::Equip, "{0}").first_each_turn(),
    ))
}
