use crate::ids::NULLSTONE_GARGOYLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nullstone Gargoyle: Flying
// Whenever the first noncreature spell of a turn is cast, counter that spell.
pub fn card() -> CardDefinition {
    let noncreature = || ObjectFilter::spell().not_type(CardType::Creature);
    CardDefinition::creature(
        NULLSTONE_GARGOYLE,
        "Nullstone Gargoyle",
        "{9}",
        &["Gargoyle"],
        4,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Any,
                noncreature().with(Predicate::NthSpellThisTurn {
                    min: 1,
                    max: Some(1),
                    among: Some(Box::new(noncreature())),
                    by_anyone: true,
                }),
            ),
            vec![],
            Effect::counter(Objects::Triggering),
        )
        .with_text("Whenever the first noncreature spell of a turn is cast, counter that spell."),
    )
}
