use crate::helpers::*;
use crate::ids::MANAFORGE_CINDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::mana::ManaType;

// Manaforge Cinder: {1}: Add {B} or {R}. Activate no more than three times each turn.
pub fn card() -> CardDefinition {
    let Ability::Activated(mut ability) = Ability::mana_ability(
        vec![mana("{1}")],
        Effect::produce(ManaProduce::Choice {
            options: vec![ManaType::Black, ManaType::Red],
            count: 1,
        }),
    ) else {
        unreachable!()
    };
    // Rule 602.5b: this ability's own activations this turn, mana abilities
    // included.
    ability.condition = Some(Condition::Not(Box::new(Condition::AmountAtLeast {
        amount: Amount::CountEvents {
            event: EventFilter::new(EventKind::AbilityActivated)
                .with(EventPredicate::ThisAbility)
                .with(EventPredicate::IncludingManaAbilities),
            window: Window::ThisTurn,
        },
        n: 3,
    })));
    CardDefinition::creature(
        MANAFORGE_CINDER,
        "Manaforge Cinder",
        "{B/R}",
        &["Elemental", "Shaman"],
        1,
        1,
    )
    .with_ability(Ability::Activated(ability))
}
