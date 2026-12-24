use crate::helpers::*;
use crate::ids::TERRITORIAL_SCYTHECAT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Territorial Scythecat: Trample
// Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERRITORIAL_SCYTHECAT,
        "Territorial Scythecat",
        "{2}{G}",
        &["Cat"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::plus_one_counters_on_self(1)).with_text(
            "Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.",
        ),
    )
}
