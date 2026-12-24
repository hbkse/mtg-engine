use crate::ids::DOSAN_THE_FALLING_LEAF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Dosan the Falling Leaf: Players can cast spells only during their own turns.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOSAN_THE_FALLING_LEAF,
        "Dosan the Falling Leaf",
        "{1}{G}{G}",
        &["Human", "Monk"],
        2,
        2,
    )
    .legendary()
    // Two players: each can't cast while it's the other's turn.
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::YourTurn)),
        StaticAbility::CantCast {
            spells: ObjectFilter::spell(),
            casters: Who::You,
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::CantCast {
            spells: ObjectFilter::spell(),
            casters: Who::Opponent,
        },
    ))
}
