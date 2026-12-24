use crate::helpers::*;
use crate::ids::MONSTROUS_HOUND;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Monstrous Hound: This creature can't attack unless you control more lands than defending player.
// This creature can't block unless you control more lands than attacking player.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    let outnumbered = |restriction: Restriction| {
        Ability::as_long_as(
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(count(lands().you_control())),
                    Box::new(count(lands().opponent_controls())),
                ),
                n: 1,
            })),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction,
            },
        )
    };
    CardDefinition::creature(MONSTROUS_HOUND, "Monstrous Hound", "{3}{R}", &["Dog"], 4, 4)
        // Two players: the defending player as it attacks, and the attacking player as it
        // blocks, is its controller's opponent (rules 508.1c, 509.1b).
        .with_ability(outnumbered(Restriction::CantAttack))
        .with_ability(outnumbered(Restriction::CantBlock))
}
