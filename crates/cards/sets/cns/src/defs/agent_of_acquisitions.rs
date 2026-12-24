use crate::helpers::*;
use crate::ids::AGENT_OF_ACQUISITIONS;
use mtg_engine_core::card::{CardDefinition, CardType};

// Agent of Acquisitions: Draft this card face up.
// Instead of drafting a card from a booster pack, you may draft each card in that booster pack, one at a time. If you do, turn this card face down and you can't draft cards for the rest of this draft round. (You may look at booster packs passed to you.)
pub fn card() -> CardDefinition {
    // Both abilities function only during a draft, and our games don't begin
    // with one.
    CardDefinition::creature(
        AGENT_OF_ACQUISITIONS,
        "Agent of Acquisitions",
        "{2}",
        &["Construct"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(refers_to_the_draft())
}
