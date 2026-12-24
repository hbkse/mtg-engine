use crate::helpers::*;
use crate::ids::LEOVOLDS_OPERATIVE;
use mtg_engine_core::card::CardDefinition;

// Leovold's Operative: Draft this card face up.
// As you draft a card, you may draft an additional card from that booster pack. If you do, turn this card face down, then pass the next booster pack without drafting a card from it. (You may look at that booster pack.)
pub fn card() -> CardDefinition {
    // Both abilities function only during a draft, and our games don't begin
    // with one.
    CardDefinition::creature(
        LEOVOLDS_OPERATIVE,
        "Leovold's Operative",
        "{2}{G}",
        &["Elf", "Rogue"],
        3,
        2,
    )
    .with_ability(refers_to_the_draft())
}
