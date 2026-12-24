use crate::helpers::*;
use crate::ids::THE_DUKE_REBEL_SENTRY;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Duke, Rebel Sentry: The Duke enters with a +1/+1 counter on him.
// {T}, Remove a counter from The Duke: Put a +1/+1 counter on another target creature you control. It gains hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_DUKE_REBEL_SENTRY,
        "The Duke, Rebel Sentry",
        "{W}",
        &["Human", "Rebel", "Ally"],
        0,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::remove_counters_from(ObjectFilter::attached_self(), None, 1),
            ],
            vec![TargetSpec::creature().you_control().other()],
            Effect::seq(vec![
                plus_one_counter_on(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
            ]),
        )
        .with_text("{T}, Remove a counter from The Duke: Put a +1/+1 counter on another target creature you control. It gains hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)"),
    )
}
