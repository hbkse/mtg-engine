use crate::ids::DEATHS_HEAD_BUZZARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Death's-Head Buzzard: Flying
// When this creature dies, all creatures get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHS_HEAD_BUZZARD,
        "Death's-Head Buzzard",
        "{1}{B}{B}",
        &["Bird"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::pump(Objects::Matching(ObjectFilter::creature()), -1, -1),
        )
        .with_text("When this creature dies, all creatures get -1/-1 until end of turn."),
    )
}
