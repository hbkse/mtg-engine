use crate::helpers::*;
use crate::ids::IRON_MAN_FUTURIST_PARAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Iron Man, Futurist Paragon: Flying
// At the beginning of combat on your turn, target artifact or creature becomes an artifact creature with base power and toughness 5/5 and gains flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IRON_MAN_FUTURIST_PARAGON, "Iron Man, Futurist Paragon", "{4}{U}{U}", &["Human", "Hero"], 5, 5)
.also_type(CardType::Artifact)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(
    Trigger::step_begins(Step::BeginningOfCombat, Who::You),
    vec![TargetSpec::object(artifact_or_creature())],
    // Rule 205.1b: it keeps its other types; 611.2a: no duration.
    Effect::Continuous {
        what: Objects::Target(0),
        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
            add_types: vec![CardType::Artifact, CardType::Creature],
            set_base_pt: Some((5, 5)),
            add_abilities: vec![Ability::Keyword(Keyword::Flying)],
            ..Default::default()
        }),
        until_end_of_turn: false,
    },
).with_text("At the beginning of combat on your turn, target artifact or creature becomes an artifact creature with base power and toughness 5/5 and gains flying."))
}
