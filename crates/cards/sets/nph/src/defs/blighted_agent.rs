use crate::ids::BLIGHTED_AGENT;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Blighted Agent: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIGHTED_AGENT,
        "Blighted Agent",
        "{1}{U}",
        &["Phyrexian", "Human", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Infect])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
