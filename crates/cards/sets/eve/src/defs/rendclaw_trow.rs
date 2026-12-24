use crate::ids::RENDCLAW_TROW;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Rendclaw Trow: Wither (This deals damage to creatures in the form of -1/-1 counters.)
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RENDCLAW_TROW, "Rendclaw Trow", "{2}{B/G}", &["Troll"], 2, 2)
        .with_keywords(&[Keyword::Wither])
        .with_ability(Ability::persist())
}
