use crate::ids::PTERAFRACTYL;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Pterafractyl: Flying
// This creature enters with X +1/+1 counters on it.
// When this creature enters, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PTERAFRACTYL,
        "Pterafractyl",
        "{X}{G}{U}",
        &["Dinosaur", "Fractal"],
        1,
        0,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(
        Ability::when_enters(Effect::gain_life(2))
            .with_text("When this creature enters, you gain 2 life."),
    )
}
