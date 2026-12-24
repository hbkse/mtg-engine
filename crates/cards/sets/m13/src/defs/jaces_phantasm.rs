use crate::helpers::*;
use crate::ids::JACES_PHANTASM;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Jace's Phantasm: Flying
// This creature gets +4/+4 as long as an opponent has ten or more cards in their graveyard.
pub fn card() -> CardDefinition {
    // Rule 404.1: each player's own graveyard.
    let an_opponent_has_ten = Condition::AmountAtLeast {
        amount: Amount::CountPlayers {
            players: PlayerRef::EachOpponent,
            condition: Box::new(Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                ),
                n: 10,
            }),
        },
        n: 1,
    };
    CardDefinition::creature(
        JACES_PHANTASM,
        "Jace's Phantasm",
        "{U}",
        &["Illusion"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::as_long_as(
        an_opponent_has_ten,
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(4),
            toughness: Amount::Fixed(4),
        },
    ))
}
