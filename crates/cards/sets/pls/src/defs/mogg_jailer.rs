use crate::helpers::*;
use crate::ids::MOGG_JAILER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Mogg Jailer: This creature can't attack if defending player controls an untapped creature with power 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOGG_JAILER, "Mogg Jailer", "{1}{R}", &["Goblin"], 2, 2)
        // Rule 508.1c: in a two-player game the defending player is the
        // opponent.
        .with_ability(Ability::as_long_as(
            Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(one_exists(
                    ObjectFilter::creature()
                        .controlled_by_that_player()
                        .tapped(false)
                        .max_power(2),
                )),
            },
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantAttack,
            },
        ))
}
