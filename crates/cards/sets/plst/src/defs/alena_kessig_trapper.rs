use crate::helpers::*;
use crate::ids::ALENA_KESSIG_TRAPPER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::FirstStrike};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType::Red;

// Alena, Kessig Trapper: First strike
// {T}: Add an amount of {R} equal to the greatest power among creatures you control that entered this turn.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALENA_KESSIG_TRAPPER,
        "Alena, Kessig Trapper",
        "{4}{R}",
        &["Human", "Scout"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[FirstStrike, mtg_engine_core::ability::Keyword::Partner])
    // Rule 605.1a: no target, and it could add mana. Ruling: whatever is a
    // creature you control now and entered this turn counts, whatever it
    // entered as and under whose control.
    .with_ability(Ability::mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::ChoiceCounted {
            options: vec![Red],
            count: Amount::Aggregate {
                over: Objects::Matching(creatures_you_control().entered_zone_this_turn()),
                what: Aggregate::GreatestPower,
            },
        }),
    ))
}
