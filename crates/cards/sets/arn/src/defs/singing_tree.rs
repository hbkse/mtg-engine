use crate::ids::SINGING_TREE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Singing Tree: {T}: Target attacking creature has base power 0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SINGING_TREE, "Singing Tree", "{3}{G}", &["Plant"], 0, 3).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::SetBasePowerToughness {
                what: Objects::Target(0),
                power: Some(Amount::Fixed(0)),
                toughness: None,
                until_end_of_turn: true,
            },
        )
        .with_text("{T}: Target attacking creature has base power 0 until end of turn."),
    )
}
