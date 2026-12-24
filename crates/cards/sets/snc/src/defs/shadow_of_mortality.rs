use crate::helpers::*;
use crate::ids::SHADOW_OF_MORTALITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, PlayerRef};

// Shadow of Mortality: If your life total is less than your starting life total, this spell costs {X} less to cast, where X is the difference.
pub fn card() -> CardDefinition {
    // Rule 601.2f: the reduction can't go below zero, so a life total at or
    // above the starting total reduces nothing.
    CardDefinition::creature(
        SHADOW_OF_MORTALITY,
        "Shadow of Mortality",
        "{13}{B}{B}",
        &["Avatar"],
        7,
        7,
    )
    .with_ability(Ability::CostsLessMana {
        mana: cost("{1}"),
        times: Amount::Minus(
            Box::new(Amount::StartingLife),
            Box::new(Amount::LifeOf(PlayerRef::Controller)),
        ),
    })
}
