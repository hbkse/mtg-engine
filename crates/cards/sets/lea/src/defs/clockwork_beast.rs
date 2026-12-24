use crate::helpers::*;
use crate::ids::CLOCKWORK_BEAST;
use mtg_engine_core::card::{CardDefinition, CardType};

// Clockwork Beast: This creature enters with seven +1/+0 counters on it.
// At end of combat, if this creature attacked or blocked this combat, remove a +1/+0 counter from it.
// {X}, {T}: Put up to X +1/+0 counters on this creature. This ability can't cause the total number of +1/+0 counters on this creature to be greater than seven. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    clockwork(
        CardDefinition::creature(CLOCKWORK_BEAST, "Clockwork Beast", "{6}", &["Beast"], 0, 4)
            .also_type(CardType::Artifact),
        7,
        "seven",
    )
}
