use crate::helpers::*;
use crate::ids::ECCENTRIC_APPRENTICE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Eccentric Apprentice: Flying
// When this creature enters, venture into the dungeon. (Enter the first room or advance to the next room.)
// At the beginning of combat on your turn, if you've completed a dungeon, up to one target creature becomes a Bird with base power and toughness 1/1 and flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ECCENTRIC_APPRENTICE,
        "Eccentric Apprentice",
        "{2}{U}",
        &["Tiefling", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 701.49.
    .with_ability(
        Ability::when_enters(Effect::venture())
            .with_text("When this creature enters, venture into the dungeon."),
    )
    // Rules 309.7, 205.1a: "becomes a Bird" replaces its creature types.
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            Condition::completed_dungeon(None),
            vec![TargetSpec::object(ObjectFilter::creature()).optional()],
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_all_creature_types: true,
                    add_subtypes: strings(&["Bird"]),
                    set_base_pt: Some((1, 1)),
                    add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        )
        .with_text("At the beginning of combat on your turn, if you've completed a dungeon, up to one target creature becomes a Bird with base power and toughness 1/1 and flying until end of turn."),
    )
}
