use crate::helpers::*;
use crate::ids::DWARVEN_WEAPONSMITH;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Dwarven Weaponsmith: {T}, Sacrifice an artifact: Put a +1/+1 counter on target creature. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWARVEN_WEAPONSMITH,
        "Dwarven Weaponsmith",
        "{1}{R}",
        &["Dwarf", "Artificer"],
        1,
        1,
    )
    .with_ability(
        activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(Artifact).you_control()),
            ],
            vec![TargetSpec::creature()],
            plus_one_counter(Objects::Target(0)),
            false,
            false,
            Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ])),
        )
        .with_text("{T}, Sacrifice an artifact: Put a +1/+1 counter on target creature. Activate only during your upkeep."),
    )
}
