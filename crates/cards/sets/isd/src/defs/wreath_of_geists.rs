use crate::helpers::*;
use crate::ids::WREATH_OF_GEISTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Wreath of Geists: Enchant creature
// Enchanted creature gets +X/+X, where X is the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WREATH_OF_GEISTS,
        "Wreath of Geists",
        "{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: count(creature_card_in_your_graveyard()),
        toughness: count(creature_card_in_your_graveyard()),
    }))
}
