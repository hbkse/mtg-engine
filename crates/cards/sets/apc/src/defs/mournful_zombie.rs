use crate::helpers::*;
use crate::ids::MOURNFUL_ZOMBIE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mournful Zombie: {W}, {T}: Target player gains 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOURNFUL_ZOMBIE,
        "Mournful Zombie",
        "{2}{B}",
        &["Zombie"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{W}, {T}: Target player gains 1 life."),
    )
}
