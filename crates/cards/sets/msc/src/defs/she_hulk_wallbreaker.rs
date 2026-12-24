use crate::helpers::*;
use crate::ids::SHE_HULK_WALLBREAKER;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// She-Hulk, Wallbreaker: Trample
// Other Heroes you control have trample.
// Whenever a Hero you control becomes blocked, put a +1/+1 counter on that Hero for each creature blocking it.
pub fn card() -> CardDefinition {
    let heroes = || ObjectFilter::permanent().subtype("Hero").you_control();
    CardDefinition::creature(
        SHE_HULK_WALLBREAKER,
        "She-Hulk, Wallbreaker",
        "{5}{R}",
        &["Gamma", "Hero"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(Ability::grant(heroes().other(), Trample))
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: heroes(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::PutCounters {
                on: Objects::Triggering,
                counter: CounterKind::PlusOnePlusOne,
                count: count(
                    ObjectFilter::creature().blocking(
                        ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering)),
                    ),
                ),
            },
        )
        .with_text("Whenever a Hero you control becomes blocked, put a +1/+1 counter on that Hero for each creature blocking it."),
    )
}
