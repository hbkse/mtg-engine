use crate::helpers::*;
use crate::ids::LIBRARY_OF_ALEXANDRIA;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Library of Alexandria: {T}: Add {C}.
// {T}: Draw a card. Activate only if you have exactly seven cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(LIBRARY_OF_ALEXANDRIA, "Library of Alexandria")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::AmountEquals {
                    amount: count(ObjectFilter::card_in_hand().you_own()),
                    n: 7,
                }),
                ..ActivatedAbility::new(vec![Cost::Tap], vec![], Effect::draw(1))
            })
            .with_text("{T}: Draw a card. Activate only if you have exactly seven cards in hand."),
        )
}
