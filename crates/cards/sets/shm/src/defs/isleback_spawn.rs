use crate::helpers::*;
use crate::ids::ISLEBACK_SPAWN;
use mtg_engine_core::ability::{Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Isleback Spawn: Shroud (This creature can't be the target of spells or abilities.)
// This creature gets +4/+8 as long as a library has twenty or fewer cards in it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ISLEBACK_SPAWN,
        "Isleback Spawn",
        "{5}{U}{U}",
        &["Kraken"],
        4,
        8,
    )
    .with_keywords(&[Keyword::Shroud])
    // Rule 402.1: judged over every player's library; it applies once
    // however many libraries are that small.
    .with_ability(self_static(
        Condition::ForAnyPlayer {
            players: PlayerRef::EachPlayer,
            condition: Box::new(Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::card_in_library().owned_by(ControllerFilter::ThatPlayer),
                ),
                n: 21,
            }))),
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(4),
            toughness: Amount::Fixed(8),
        },
    ))
}
