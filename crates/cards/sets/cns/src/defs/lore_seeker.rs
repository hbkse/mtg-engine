use crate::helpers::*;
use crate::ids::LORE_SEEKER;
use mtg_engine_core::card::{CardDefinition, CardType};

// Lore Seeker: Reveal this card as you draft it. After you draft this card, you may add a booster pack to the draft. (Your next pick is from that booster pack. Pass it to the next player and it's drafted this draft round.)
pub fn card() -> CardDefinition {
    // Its ability functions only during a draft, and our games don't begin with
    // one.
    CardDefinition::creature(LORE_SEEKER, "Lore Seeker", "{2}", &["Construct"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(refers_to_the_draft())
}
