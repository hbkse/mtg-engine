use crate::ids::SOUVENIR_SNATCHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Souvenir Snatcher: Mutate {5}{U} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Flying
// Whenever this creature mutates, gain control of target noncreature artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOUVENIR_SNATCHER,
        "Souvenir Snatcher",
        "{4}{U}",
        &["Bird"],
        4,
        4,
    )
    .mutate("{5}{U}")
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .not_type(CardType::Creature),
            )],
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
        .with_text("Whenever this creature mutates, gain control of target noncreature artifact."),
    )
}
