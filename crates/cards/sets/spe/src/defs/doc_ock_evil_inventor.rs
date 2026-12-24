use crate::helpers::*;
use crate::ids::DOC_OCK_EVIL_INVENTOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Doc Ock, Evil Inventor: At the beginning of combat on your turn, target noncreature artifact you control becomes an 8/8 Robot Villain artifact creature in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOC_OCK_EVIL_INVENTOR,
        "Doc Ock, Evil Inventor",
        "{5}{U}{B}",
        &["Human", "Scientist", "Villain"],
        8,
        8,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .not_type(CardType::Creature)
                    .you_control(),
            )],
            // Rules 205.1b / 611.2a: added to its types, with no end.
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Artifact, CardType::Creature],
                    add_subtypes: strings(&["Robot", "Villain"]),
                    set_base_pt: Some((8, 8)),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("At the beginning of combat on your turn, target noncreature artifact you control becomes an 8/8 Robot Villain artifact creature in addition to its other types."),
    )
}
