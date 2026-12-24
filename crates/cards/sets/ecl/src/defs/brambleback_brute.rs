use crate::helpers::*;
use crate::ids::BRAMBLEBACK_BRUTE;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brambleback Brute: This creature enters with two -1/-1 counters on it.
// {1}{R}, Remove a counter from this creature: Target creature can't block this turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAMBLEBACK_BRUTE,
        "Brambleback Brute",
        "{2}{R}",
        &["Giant", "Warrior"],
        4,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{1}{R}"),
                Cost::remove_counters_from(ObjectFilter::attached_self(), None, 1),
            ],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("{1}{R}, Remove a counter from this creature: Target creature can't block this turn. Activate only as a sorcery."),
    )
}
