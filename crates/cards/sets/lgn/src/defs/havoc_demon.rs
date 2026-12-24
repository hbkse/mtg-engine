use crate::ids::HAVOC_DEMON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Havoc Demon: Flying
// When this creature dies, all creatures get -5/-5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAVOC_DEMON, "Havoc Demon", "{5}{B}{B}", &["Demon"], 5, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::pump(Objects::Matching(ObjectFilter::creature()), -5, -5),
            )
            .with_text("When this creature dies, all creatures get -5/-5 until end of turn."),
        )
}
