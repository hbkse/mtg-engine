use crate::ids::KEEN_EARED_SENTRY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ControllerFilter;

// Keen-Eared Sentry: You have hexproof. (You can't be the target of spells or abilities your opponents control.)
// Each opponent can't venture into the dungeon more than once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEN_EARED_SENTRY,
        "Keen-Eared Sentry",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    // Rule 702.11d.
    .with_ability(Ability::Static(StaticAbility::you_have(Ability::Keyword(
        Keyword::Hexproof,
    ))))
    // Rules 701.49 / 101.2.
    .with_ability(Ability::Static(StaticAbility::ForPlayers {
        players: ControllerFilter::Opponent,
        ability: Box::new(StaticAbility::CantVentureMoreThanOnceEachTurn),
    }))
}
