use crate::ids::SEA_LEGS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Sea Legs: Flash
// Enchant creature
// Enchanted creature gets +0/+2 as long as it's a Pirate. Otherwise, it gets -2/-0.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SEA_LEGS, "Sea Legs", "{U}", ObjectFilter::creature())
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached().subtype("Pirate"),
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(2),
        }))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached().not_subtype("Pirate"),
            power: Amount::Fixed(-2),
            toughness: Amount::Fixed(0),
        }))
}
