use crate::ids::MAGUS_OF_THE_LIBRARY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Magus of the Library: {T}: Add {C}.
// {T}: Draw a card. Activate only if you have exactly seven cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGUS_OF_THE_LIBRARY,
        "Magus of the Library",
        "{G}{G}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::AmountEquals {
                amount: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                    what: Aggregate::Count,
                },
                n: 7,
            }),
            ..ActivatedAbility::new(vec![Cost::Tap], vec![], Effect::draw(1))
        })
        .with_text("{T}: Draw a card. Activate only if you have exactly seven cards in hand."),
    )
}
