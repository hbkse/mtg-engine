use crate::helpers::*;
use crate::ids::PATRON_OF_THE_VEIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Patron of the Vein: Flying
// When this creature enters, destroy target creature an opponent controls.
// Whenever a creature an opponent controls dies, exile it and put a +1/+1 counter on each Vampire you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATRON_OF_THE_VEIN,
        "Patron of the Vein",
        "{4}{B}{B}",
        &["Vampire", "Shaman"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target creature an opponent controls."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(opponents_creature()),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Triggering),
                plus_one_counter_on(Objects::Matching(
                    ObjectFilter::permanent().subtype("Vampire").you_control(),
                )),
            ]),
        )
        .with_text("Whenever a creature an opponent controls dies, exile it and put a +1/+1 counter on each Vampire you control."),
    )
}
