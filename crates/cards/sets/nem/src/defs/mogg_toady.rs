use crate::helpers::*;
use crate::ids::MOGG_TOADY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Mogg Toady: This creature can't attack unless you control more creatures than defending player.
// This creature can't block unless you control more creatures than attacking player.
pub fn card() -> CardDefinition {
    // Two players: the defending player as it attacks, and the attacking
    // player as it blocks, is its controller's opponent (rules 508.1c, 509.1b).
    let outnumbered = |restriction: Restriction| {
        Ability::as_long_as(
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(count(creatures_you_control())),
                    Box::new(count(opponents_creatures())),
                ),
                n: 1,
            })),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction,
            },
        )
    };
    CardDefinition::creature(MOGG_TOADY, "Mogg Toady", "{1}{R}", &["Goblin"], 2, 2)
        .with_ability(outnumbered(Restriction::CantAttack))
        .with_ability(outnumbered(Restriction::CantBlock))
}
