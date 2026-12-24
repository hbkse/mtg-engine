use crate::helpers::*;
use crate::ids::VETERAN_BRAWLERS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Veteran Brawlers: This creature can't attack if defending player controls an untapped land.
// This creature can't block if you control an untapped land.
pub fn card() -> CardDefinition {
    let untapped_land = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .tapped(false)
    };
    CardDefinition::creature(
        VETERAN_BRAWLERS,
        "Veteran Brawlers",
        "{1}{R}",
        &["Human", "Soldier"],
        4,
        4,
    )
    // Rule 508.1c: in a two-player game the defending player is the
    // opponent.
    .with_ability(Ability::as_long_as(
        Condition::ForAnyPlayer {
            players: PlayerRef::EachOpponent,
            condition: Box::new(one_exists(untapped_land().controlled_by_that_player())),
        },
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttack,
        },
    ))
    // Rule 509.1b.
    .with_ability(Ability::as_long_as(
        you_control_one(untapped_land()),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        },
    ))
}
