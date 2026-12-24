use crate::helpers::*;
use crate::ids::LORESEEKERS_STONE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Loreseeker's Stone: {3}, {T}: Draw three cards. This ability costs {1} more to activate for each card in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LORESEEKERS_STONE, "Loreseeker's Stone", "{6}").with_ability(
    // Ruling: the cards in hand as it's activated.
    Ability::Activated(ActivatedAbility {
        costs_more: Some(count(ObjectFilter::card_in_hand().you_own())),
        ..ActivatedAbility::new(vec![mana("{3}"), Cost::Tap], vec![], Effect::draw(3))
    })
    .with_text("{3}, {T}: Draw three cards. This ability costs {1} more to activate for each card in your hand."),
)
}
