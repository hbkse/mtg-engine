use crate::ids::NAMOR_SCOURGE_OF_THE_SEAS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Namor, Scourge of the Seas: Flying
// Each other Merfolk you control with a +1/+1 counter on it has flying.
// At the beginning of combat on your turn, target creature you control connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NAMOR_SCOURGE_OF_THE_SEAS,
        "Namor, Scourge of the Seas",
        "{3}{U}{U}",
        &["Mutant", "Merfolk", "Villain"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .subtype("Merfolk")
            .you_control()
            .with_counter(CounterKind::PlusOnePlusOne)
            .other(),
        Keyword::Flying,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control()],
            Effect::connive_objects(Objects::Target(0)),
        )
        .with_text(
            "At the beginning of combat on your turn, target creature you control connives.",
        ),
    )
}
