use crate::helpers::*;
use crate::ids::DAGHATAR_THE_ADAMANT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Daghatar the Adamant: Vigilance
// Daghatar enters with four +1/+1 counters on it.
// {1}{B/G}{B/G}: Move a +1/+1 counter from target creature onto a second target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAGHATAR_THE_ADAMANT,
        "Daghatar the Adamant",
        "{3}{W}",
        &["Human", "Warrior"],
        0,
        0,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(4),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B/G}{B/G}")],
            vec![TargetSpec::creature(), TargetSpec::creature()],
            Effect::MoveCounters {
                from: Objects::Target(0),
                to: Objects::Target(1),
                counter: Some(CounterKind::PlusOnePlusOne),
                count: Some(Amount::Fixed(1)),
            },
        )
        .with_text("{1}{B/G}{B/G}: Move a +1/+1 counter from target creature onto a second target creature."),
    )
}
