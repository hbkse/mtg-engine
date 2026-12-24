use crate::helpers::*;
use crate::ids::VIVIEN_OF_THE_ARKBOW;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Vivien of the Arkbow: +2: Put two +1/+1 counters on up to one target creature.
// −3: Target creature you control deals damage equal to its power to target creature you don't control.
// −9: Creatures you control get +4/+4 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        VIVIEN_OF_THE_ARKBOW,
        "Vivien of the Arkbow",
        "{4}{G}{G}",
        "Vivien",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![TargetSpec::creature().optional()],
            plus_one(Objects::Target(0), 2),
        )
        .with_text("+2: Put two +1/+1 counters on up to one target creature."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(opponents_creatures()),
            ],
            deals_its(0, 1, Quantity::Power),
        )
        .with_text("−3: Target creature you control deals damage equal to its power to target creature you don't control."),
    )
    .with_ability(
        Ability::loyalty(
            -9,
            vec![],
            Effect::seq(vec![
                pump_team(4, 4),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Trample),
            ]),
        )
        .with_text("−9: Creatures you control get +4/+4 and gain trample until end of turn."),
    )
}
