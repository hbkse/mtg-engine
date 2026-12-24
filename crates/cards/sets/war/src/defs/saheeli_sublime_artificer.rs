use crate::helpers::*;
use crate::ids::SAHEELI_SUBLIME_ARTIFICER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Saheeli, Sublime Artificer: Whenever you cast a noncreature spell, create a 1/1 colorless Servo artifact creature token.
// −2: Target artifact you control becomes a copy of another target artifact or creature you control until end of turn, except it's an artifact in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        SAHEELI_SUBLIME_ARTIFICER,
        "Saheeli, Sublime Artificer",
        "{1}{U/R}{U/R}",
        "Saheeli",
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::create_tokens(token("war", token_ids::SERVO), 1),
        )
        .with_text("Whenever you cast a noncreature spell, create a 1/1 colorless Servo artifact creature token."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                ),
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Artifact, CardType::Creature])
                        .you_control()
                        .other_than_target(0),
                ),
            ],
            Effect::BecomeCopy {
                what: Objects::Target(0),
                of: Objects::Target(1),
                except: CopyExceptions {
                    add_types: vec![CardType::Artifact],
                    ..Default::default()
                },
                keep_this_ability: false,
                until_end_of_turn: true,
            },
        )
        .with_text("−2: Target artifact you control becomes a copy of another target artifact or creature you control until end of turn, except it's an artifact in addition to its other types."),
    )
}
