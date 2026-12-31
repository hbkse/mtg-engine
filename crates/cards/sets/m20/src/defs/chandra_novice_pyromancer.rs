use crate::helpers::*;
use crate::ids::CHANDRA_NOVICE_PYROMANCER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Chandra, Novice Pyromancer: +1: Elementals you control get +2/+0 until end of turn.
// −1: Add {R}{R}.
// −2: Chandra deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        CHANDRA_NOVICE_PYROMANCER,
        "Chandra, Novice Pyromancer",
        "{3}{R}",
        "Chandra",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            pump_all(
                ObjectFilter::permanent().you_control().subtype("Elemental"),
                Amount::Fixed(2),
            ),
        )
        .with_text("+1: Elementals you control get +2/+0 until end of turn."),
    )
    .with_ability(
        // Rule 605.1a: a loyalty ability is never a mana ability.
        Ability::loyalty(
            -1,
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Red, ManaType::Red])),
        )
        .with_text("−1: Add {R}{R}."),
    )
    .with_ability(
        Ability::loyalty(-2, vec![TargetSpec::any_target()], Effect::damage(2, 0))
            .with_text("−2: Chandra deals 2 damage to any target."),
    )
}
