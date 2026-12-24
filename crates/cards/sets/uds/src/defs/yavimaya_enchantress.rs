use crate::helpers::*;
use crate::ids::YAVIMAYA_ENCHANTRESS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Yavimaya Enchantress: This creature gets +1/+1 for each enchantment on the battlefield.
pub fn card() -> CardDefinition {
    let enchantments = || count(ObjectFilter::permanent().with_type(CardType::Enchantment));
    CardDefinition::creature(
        YAVIMAYA_ENCHANTRESS,
        "Yavimaya Enchantress",
        "{2}{G}",
        &["Human", "Druid"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: enchantments(),
        toughness: enchantments(),
    }))
}
