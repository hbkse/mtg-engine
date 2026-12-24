use crate::helpers::*;
use crate::ids::BATTLE_OF_WOLF_359;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Battle of Wolf 359: All nonartifact creatures get -X/-X until end of turn, where X is the number of artifact creatures you control.
pub fn card() -> CardDefinition {
    // Counted once, as it resolves (ruling).
    let minus_x = || {
        Amount::Scaled(
            Box::new(count(
                creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
            )),
            -1,
        )
    };
    CardDefinition::sorcery(BATTLE_OF_WOLF_359, "Battle of Wolf 359", "{3}{B}{B}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().not_type(CardType::Artifact)),
            power: minus_x(),
            toughness: minus_x(),
        },
    )
}
