use crate::helpers::*;
use crate::ids::LIGHT_FROM_WITHIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;

// Light from Within: Chroma — Each creature you control gets +1/+1 for each white mana symbol in its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIGHT_FROM_WITHIN, "Light from Within", "{2}{W}{W}").with_ability(
        Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control(),
            power: Amount::Quantity {
                of: Objects::Affected,
                what: Quantity::ManaSymbols(Color::White),
            },
            toughness: Amount::Quantity {
                of: Objects::Affected,
                what: Quantity::ManaSymbols(Color::White),
            },
        }),
    )
}
