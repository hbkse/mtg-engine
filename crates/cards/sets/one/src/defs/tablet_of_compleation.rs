use crate::helpers::*;
use crate::ids::TABLET_OF_COMPLEATION;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};

// Tablet of Compleation: {T}: Put an oil counter on this artifact.
// {T}: Add {C}. Activate only if this artifact has two or more oil counters on it.
// {1}, {T}: Draw a card. Activate only if this artifact has five or more oil counters on it.
pub fn card() -> CardDefinition {
    let oil_at_least = |n: i32| Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(oil()),
        },
        n,
    };
    CardDefinition::artifact(TABLET_OF_COMPLEATION, "Tablet of Compleation", "{2}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                put_counters(Objects::This, oil(), 1),
            )
            .with_text("{T}: Put an oil counter on this artifact."),
        )
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            condition: Some(oil_at_least(2)),
            ..ActivatedAbility::new(vec![Cost::Tap], vec![], Effect::add_mana(mtg_engine_core::mana::ManaType::Colorless))
        }))
        .with_ability(
            activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                Effect::draw(1),
                false,
                false,
                Some(oil_at_least(5)),
            )
            .with_text("{1}, {T}: Draw a card. Activate only if this artifact has five or more oil counters on it."),
        )
}
