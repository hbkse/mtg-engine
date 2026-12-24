use crate::ids::POLUKRANOS_UNCHAINED;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Polukranos, Unchained: Polukranos enters with six +1/+1 counters on it. It escapes with twelve +1/+1 counters on it instead.
// If damage would be dealt to Polukranos while it has a +1/+1 counter on it, prevent that damage and remove that many +1/+1 counters from it.
// {1}{B}{G}: Polukranos fights another target creature.
// Escape—{4}{B}{G}, Exile six other cards from your graveyard.
pub fn card() -> CardDefinition {
    let enters_with = |n: i32, condition: Condition| {
        Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(n),
            condition: Some(condition),
        })
    };
    CardDefinition::creature(
        POLUKRANOS_UNCHAINED,
        "Polukranos, Unchained",
        "{2}{B}{G}",
        &["Zombie", "Hydra"],
        0,
        0,
    )
    .legendary()
    // Rules 614.1c / 702.138c: six, or twelve instead if it escaped.
    .with_ability(enters_with(
        6,
        Condition::Not(Box::new(Condition::escaped())),
    ))
    .with_ability(enters_with(12, Condition::escaped()))
    // Rules 615.1a / 615.5: "that many" is the damage prevented.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self().with_counter(CounterKind::PlusOnePlusOne)),
        to_player: None,
        from: None,
        amount: PreventionAmount::All,
        then: Some(Box::new(Effect::RemoveCounters {
            from: Objects::This,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::EventAmount,
        })),
    }))
    .with_ability(
        Ability::activated(
            vec![crate::helpers::mana("{1}{B}{G}")],
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::Fight {
                a: Objects::This,
                b: Objects::Target(0),
            },
        )
        .with_text("{1}{B}{G}: Polukranos fights another target creature."),
    )
    .with_ability(Ability::escape("{4}{B}{G}", 6))
}
