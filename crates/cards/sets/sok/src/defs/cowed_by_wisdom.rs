use crate::helpers::*;
use crate::ids::COWED_BY_WISDOM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cowed by Wisdom: Enchant creature
// Enchanted creature can't attack or block unless its controller pays {1} for each card in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        COWED_BY_WISDOM,
        "Cowed by Wisdom",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(
        StaticAbility::cost_to_attack(ObjectFilter::attached(), Who::Any, cost("{X}"))
            .or_planeswalkers()
            .with_x_is(cards_in_your_hand()),
    ))
    .with_ability(Ability::Static(
        StaticAbility::cost_to_block(ObjectFilter::attached(), cost("{X}"))
            .with_x_is(cards_in_your_hand()),
    ))
}
