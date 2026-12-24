use crate::ids::WOOLLY_RAZORBACK;
use mtg_engine_core::ability::{Ability, Keyword, PreventionAmount, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Woolly Razorback: This creature enters with three ice counters on it.
// As long as this creature has an ice counter on it, prevent all combat damage it would deal and it has defender.
// Whenever this creature blocks, remove an ice counter from it.
pub fn card() -> CardDefinition {
    let has_ice = || Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::permanent().with_counter(CounterKind::Named("ice".into())),
    };
    CardDefinition::creature(
        WOOLLY_RAZORBACK,
        "Woolly Razorback",
        "{2}{W}{W}",
        &["Boar", "Beast"],
        7,
        7,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::Named("ice".into()),
        count: Amount::Fixed(3),
        condition: None,
    }))
    .with_ability(Ability::as_long_as(
        has_ice(),
        StaticAbility::Prevent {
            combat: Some(true),
            to: None,
            to_player: None,
            from: Some(ObjectFilter::attached_self()),
            amount: PreventionAmount::All,
            then: None,
        },
    ))
    .with_ability(Ability::as_long_as(
        has_ice(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Defender)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::Named("ice".into()),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature blocks, remove an ice counter from it."),
    )
}
