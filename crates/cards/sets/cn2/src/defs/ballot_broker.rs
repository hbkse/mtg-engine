use crate::ids::BALLOT_BROKER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Ballot Broker: While voting, you may vote an additional time. (The votes can be for different choices or for the same choice.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALLOT_BROKER,
        "Ballot Broker",
        "{2}{W}",
        &["Human", "Advisor"],
        2,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::may_vote_additional_time()))
}
