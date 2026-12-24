use crate::helpers::*;
use crate::ids::HERO_OF_BRETAGARD;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, Objects, Quantity,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Hero of Bretagard: Whenever one or more cards are put into exile from your hand or a spell or ability you control exiles one or more permanents from the battlefield, put that many +1/+1 counters on this creature.
// As long as this creature has five or more counters on it, it has flying and is an Angel in addition to its other types.
// As long as this creature has ten or more counters on it, it has indestructible and is a God in addition to its other types.
pub fn card() -> CardDefinition {
    let with_counters = |n: i32, subtype: &str, keyword: Keyword| {
        Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::TotalCounters,
                },
                n,
            },
            StaticAbility::SetCharacteristics {
                filter: ObjectFilter::attached_self(),
                changes: CharacteristicChanges {
                    add_subtypes: strings(&[subtype]),
                    add_abilities: vec![Ability::Keyword(keyword)],
                    ..Default::default()
                },
            },
        )
    };
    CardDefinition::creature(
        HERO_OF_BRETAGARD,
        "Hero of Bretagard",
        "{2}{W}",
        &["Human", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            cards_exiled_from_your_hand_or_permanents_by_you(),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever one or more cards are put into exile from your hand or a spell or ability you control exiles one or more permanents from the battlefield, put that many +1/+1 counters on this creature."),
    )
    // Counters of any kind (its ruling).
    .with_ability(with_counters(5, "Angel", Keyword::Flying))
    .with_ability(with_counters(10, "God", Keyword::Indestructible))
}
