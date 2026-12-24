use crate::helpers::*;
use crate::ids::HELLHOLE_FLAILER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Hellhole Flailer: Unleash
// {2}{B}{R}, Sacrifice this creature: It deals damage equal to its power to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELLHOLE_FLAILER,
        "Hellhole Flailer",
        "{1}{B}{R}",
        &["Ogre", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}{R}"), Cost::SacrificeThis],
            vec![TargetSpec::player_or_planeswalker()],
            // Rule 608.2h: its power as it last existed on the battlefield.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("{2}{B}{R}, Sacrifice this creature: It deals damage equal to its power to target player or planeswalker."),
    )
    .unleash()
}
