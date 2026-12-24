use crate::ids::ICHOR_RATS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Ichor Rats: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// When this creature enters, each player gets a poison counter.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICHOR_RATS,
        "Ichor Rats",
        "{1}{B}{B}",
        &["Phyrexian", "Rat"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Infect])
    .with_ability(
        Ability::when_enters(Effect::poison_counters(PlayerRef::EachPlayer, 1))
            .with_text("When this creature enters, each player gets a poison counter."),
    )
}
