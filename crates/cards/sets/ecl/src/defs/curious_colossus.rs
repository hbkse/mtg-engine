use crate::ids::CURIOUS_COLOSSUS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Curious Colossus: When this creature enters, each creature target opponent controls loses all abilities, becomes a Coward in addition to its other types, and has base power and toughness 1/1.
// (No duration: for as long as each of those creatures stays on the
// battlefield, rule 611.2a; only the creatures there now, 611.2c.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CURIOUS_COLOSSUS,
        "Curious Colossus",
        "{5}{W}{W}",
        &["Giant", "Warrior"],
        7,
        7,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::Continuous {
                what: Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_all_abilities: true,
                    add_subtypes: vec!["Coward".to_string()],
                    set_base_pt: Some((1, 1)),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("When this creature enters, each creature target opponent controls loses all abilities, becomes a Coward in addition to its other types, and has base power and toughness 1/1."),
    )
}
