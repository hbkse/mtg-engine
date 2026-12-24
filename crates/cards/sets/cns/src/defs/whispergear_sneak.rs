use crate::helpers::*;
use crate::ids::WHISPERGEAR_SNEAK;
use mtg_engine_core::card::{CardDefinition, CardType};

// Whispergear Sneak: Draft this card face up.
// During the draft, you may turn this card face down. If you do, look at any unopened booster pack in the draft or any booster pack not being looked at by another player.
pub fn card() -> CardDefinition {
    // Both abilities function only during a draft, and our games don't begin
    // with one.
    CardDefinition::creature(
        WHISPERGEAR_SNEAK,
        "Whispergear Sneak",
        "{1}",
        &["Construct"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(refers_to_the_draft())
}
