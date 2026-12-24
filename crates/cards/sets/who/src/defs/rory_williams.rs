use crate::ids::RORY_WILLIAMS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Rory Williams: Partner with Amy Pond (When this creature enters, target player may put Amy Pond into their hand from their library, then shuffle.)
// First strike, lifelink
// The Last Centurion — When you cast this spell from anywhere other than exile, exile it with three time counters on it. It gains suspend. Then investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RORY_WILLIAMS,
        "Rory Williams",
        "{W}{U}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .legendary()
    .partner_with("Amy Pond")
    .with_keywords(&[Keyword::FirstStrike, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell()
                    .this()
                    .with(Predicate::Not(Box::new(Predicate::CastFrom(FilterZone::Exile)))),
            ),
            vec![],
            Effect::seq(vec![
                // Only while it's still that spell (400.7).
                Effect::exile(Objects::Matching(ObjectFilter::spell().this())).named("exiled"),
                Effect::PutCounters {
                    on: Objects::named("exiled"),
                    counter: CounterKind::time(),
                    count: Amount::Fixed(3),
                },
                Effect::gain_suspend(Objects::named("exiled")),
                Effect::investigate(),
            ]),
        )
        .with_text("The Last Centurion — When you cast this spell from anywhere other than exile, exile it with three time counters on it. It gains suspend. Then investigate."),
    )
}
