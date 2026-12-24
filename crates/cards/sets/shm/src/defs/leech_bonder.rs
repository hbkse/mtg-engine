use crate::helpers::*;
use crate::ids::LEECH_BONDER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Leech Bonder: This creature enters with two -1/-1 counters on it.
// {U}, {Q}: Move a counter from target creature onto a second target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEECH_BONDER,
        "Leech Bonder",
        "{2}{U}",
        &["Merfolk", "Soldier"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Untap],
            vec![
                TargetSpec::creature(),
                TargetSpec::object(ObjectFilter::creature().other_than_target(0)).separate_word(),
            ],
            // Rules 122.5 / 608.2d: a counter of any kind, chosen as it
            // resolves.
            Effect::MoveCounters {
                from: Objects::Target(0),
                to: Objects::Target(1),
                counter: None,
                count: Some(Amount::Fixed(1)),
            },
        )
        .with_text("{U}, {Q}: Move a counter from target creature onto a second target creature."),
    )
}
