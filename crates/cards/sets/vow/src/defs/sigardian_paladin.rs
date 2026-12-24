use crate::helpers::*;
use crate::ids::SIGARDIAN_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sigardian Paladin: As long as you've put one or more +1/+1 counters on a creature this turn, this creature has trample and lifelink.
// {1}{G}{W}: Target creature you control with a +1/+1 counter on it gains trample and lifelink until end of turn.
pub fn card() -> CardDefinition {
    let grant = |k: Keyword| StaticAbility::GrantAbility {
        filter: ObjectFilter::attached_self(),
        ability: Box::new(Ability::Keyword(k)),
    };
    // Rules 122.6, 603.2: counters you put on a creature this turn.
    let put_counters = Condition::happened_this_turn(
        EventFilter::new(EventKind::CountersPut)
            .object(ObjectFilter::creature())
            .with(EventPredicate::Counter(CounterKind::PlusOnePlusOne))
            .by(Who::You),
    );
    CardDefinition::creature(
        SIGARDIAN_PALADIN,
        "Sigardian Paladin",
        "{2}{G}{W}",
        &["Human", "Knight"],
        4,
        4,
    )
    .with_ability(Ability::as_long_as(
        put_counters.clone(),
        grant(Keyword::Trample),
    ))
    .with_ability(Ability::as_long_as(put_counters, grant(Keyword::Lifelink)))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}{W}")],
            vec![TargetSpec::object(
                creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
            )],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
            ]),
        )
        .with_text("{1}{G}{W}: Target creature you control with a +1/+1 counter on it gains trample and lifelink until end of turn."),
    )
}
