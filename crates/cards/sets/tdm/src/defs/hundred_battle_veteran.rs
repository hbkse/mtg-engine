use crate::ids::HUNDRED_BATTLE_VETERAN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Hundred-Battle Veteran: As long as there are three or more different kinds of counters among creatures you control, this creature gets +2/+4.
// You may cast this card from your graveyard. If you do, it enters with a finality counter on it. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNDRED_BATTLE_VETERAN,
        "Hundred-Battle Veteran",
        "{3}{B}",
        &["Zombie", "Warrior"],
        4,
        2,
    )
    // Rule 122.1: kinds of counters, each counted once.
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::creature().you_control()),
                what: Aggregate::DistinctCounterKinds,
            },
            n: 3,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(4),
        },
    ))
    .with_ability(Ability::CastFromGraveyardWithCosts(vec![]))
    // Rule 122.1h: the finality counter, only when cast from the graveyard.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::finality(),
        count: 1.into(),
        condition: Some(Condition::CastFromGraveyard),
    }))
}
