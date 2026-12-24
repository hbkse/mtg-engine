use crate::helpers::*;
use crate::ids::CLOCKWORK_AVIAN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Clockwork Avian: Flying
// This creature enters with four +1/+0 counters on it.
// At end of combat, if this creature attacked or blocked this combat, remove a +1/+0 counter from it.
// {X}, {T}: Put up to X +1/+0 counters on this creature. This ability can't cause the total number of +1/+0 counters on this creature to be greater than four. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    clockwork(
        CardDefinition::creature(CLOCKWORK_AVIAN, "Clockwork Avian", "{5}", &["Bird"], 0, 4)
            .also_type(CardType::Artifact)
            .with_keywords(&[Keyword::Flying]),
        4,
        "four",
    )
}
