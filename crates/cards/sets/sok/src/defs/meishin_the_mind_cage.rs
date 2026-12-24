use crate::helpers::*;
use crate::ids::MEISHIN_THE_MIND_CAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Meishin, the Mind Cage: All creatures get -X/-0, where X is the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        MEISHIN_THE_MIND_CAGE,
        "Meishin, the Mind Cage",
        "{4}{U}{U}{U}",
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::creature(),
        power: Amount::Scaled(Box::new(cards_in_your_hand()), -1),
        toughness: Amount::Fixed(0),
    }))
}
