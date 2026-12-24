use crate::helpers::*;
use crate::ids::GNAWING_ZOMBIE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Gnawing Zombie: {1}{B}, Sacrifice a creature: Target player loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GNAWING_ZOMBIE,
        "Gnawing Zombie",
        "{1}{B}",
        &["Zombie"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![TargetSpec::player()],
            Effect::seq(vec![lose(1, PlayerRef::Target(0)), Effect::gain_life(1)]),
        )
        .with_text("{1}{B}, Sacrifice a creature: Target player loses 1 life and you gain 1 life."),
    )
}
