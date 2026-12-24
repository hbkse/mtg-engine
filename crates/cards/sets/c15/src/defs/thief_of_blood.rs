use crate::ids::THIEF_OF_BLOOD;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Thief of Blood: Flying
// As this creature enters, remove all counters from all permanents. This creature enters with a +1/+1 counter on it for each counter removed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THIEF_OF_BLOOD,
        "Thief of Blood",
        "{4}{B}{B}",
        &["Vampire"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    // Rules 614.1c / 614.12: as it enters, before it's on the
    // battlefield; its own counters come with it.
    .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::seq(vec![
            Effect::RemoveAllCounters(Objects::Matching(ObjectFilter::permanent()))
                .named("removed"),
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::named("removed"),
            },
        ])),
    }))
}
