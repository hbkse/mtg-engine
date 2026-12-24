use crate::helpers::*;
use crate::ids::EXPEDITION_LOOKOUT;
use mtg_engine_core::ability::{Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Expedition Lookout: Defender
// As long as an opponent has eight or more cards in their graveyard, this creature can attack as though it didn't have defender and it can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXPEDITION_LOOKOUT,
        "Expedition Lookout",
        "{1}{U}",
        &["Merfolk", "Rogue"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(self_static(
        opponent_has_eight_in_graveyard(),
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
    .with_ability(self_static(
        opponent_has_eight_in_graveyard(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}
