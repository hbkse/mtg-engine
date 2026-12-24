use crate::helpers::*;
use crate::ids::KAGEMAROS_CLUTCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Kagemaro's Clutch: Enchant creature
// Enchanted creature gets -X/-X, where X is the number of cards in your hand.
pub fn card() -> CardDefinition {
    let x = || Amount::Scaled(Box::new(cards_in_your_hand()), -1);
    CardDefinition::aura(
        KAGEMAROS_CLUTCH,
        "Kagemaro's Clutch",
        "{3}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: x(),
        toughness: x(),
    }))
}
