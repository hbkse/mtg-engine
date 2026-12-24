use crate::helpers::*;
use crate::ids::COGWORK_LIBRARIAN;
use mtg_engine_core::card::{CardDefinition, CardType};

// Cogwork Librarian: Draft this card face up.
// As you draft a card, you may draft an additional card from that booster pack. If you do, put this card into that booster pack.
pub fn card() -> CardDefinition {
    // Both abilities function only during a draft, and our games don't begin
    // with one.
    CardDefinition::creature(
        COGWORK_LIBRARIAN,
        "Cogwork Librarian",
        "{4}",
        &["Construct"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(refers_to_the_draft())
}
