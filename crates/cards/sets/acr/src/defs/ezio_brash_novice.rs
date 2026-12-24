use crate::helpers::*;
use crate::ids::EZIO_BRASH_NOVICE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ezio, Brash Novice: Whenever Ezio attacks, put a +1/+1 counter on it.
// As long as Ezio has two or more counters on it, it has first strike and is an Assassin in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EZIO_BRASH_NOVICE,
        "Ezio, Brash Novice",
        "{1}{R/W}",
        &["Human"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(Trigger::this_attacks(), vec![], plus_counter(Objects::This))
            .with_text("Whenever Ezio attacks, put a +1/+1 counter on it."),
    )
    // Counters of any kind.
    .with_ability(self_static(
        Condition::AmountAtLeast {
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::TotalCounters,
            },
            n: 2,
        },
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                add_subtypes: vec!["Assassin".to_string()],
                add_abilities: vec![Ability::Keyword(Keyword::FirstStrike)],
                ..Default::default()
            },
        },
    ))
}
