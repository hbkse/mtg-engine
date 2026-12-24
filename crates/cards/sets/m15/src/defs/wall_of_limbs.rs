use crate::helpers::*;
use crate::ids::WALL_OF_LIMBS;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Wall of Limbs: Defender (This creature can't attack.)
// Whenever you gain life, put a +1/+1 counter on this creature.
// {5}{B}{B}, Sacrifice this creature: Target player loses X life, where X is this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_LIMBS,
        "Wall of Limbs",
        "{2}{B}",
        &["Zombie", "Wall"],
        0,
        3,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{B}{B}"), Cost::SacrificeThis],
            vec![TargetSpec::player()],
            // Rule 608.2h: its power as it last existed on the battlefield.
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("{5}{B}{B}, Sacrifice this creature: Target player loses X life, where X is this creature's power."),
    )
}
