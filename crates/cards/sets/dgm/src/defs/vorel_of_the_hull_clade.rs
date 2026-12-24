use crate::helpers::*;
use crate::ids::VOREL_OF_THE_HULL_CLADE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vorel of the Hull Clade: {G}{U}, {T}: Double the number of each kind of counter on target artifact, creature, or land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VOREL_OF_THE_HULL_CLADE, "Vorel of the Hull Clade", "{1}{G}{U}", &["Human", "Merfolk"], 1, 4).legendary().with_ability(
        Ability::activated(
            vec![mana("{G}{U}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[
                    CardType::Artifact,
                    CardType::Creature,
                    CardType::Land,
                ]),
            )],
            Effect::DoubleCounters {
                on: Objects::Target(0),
                counter: None,
            },
        )
        .with_text("{G}{U}, {T}: Double the number of each kind of counter on target artifact, creature, or land."),
    )
}
