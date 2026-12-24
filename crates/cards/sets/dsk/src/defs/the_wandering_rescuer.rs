use crate::helpers::*;
use crate::ids::THE_WANDERING_RESCUER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// The Wandering Rescuer: Flash
// Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Double strike
// Other tapped creatures you control have hexproof.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_WANDERING_RESCUER,
        "The Wandering Rescuer",
        "{3}{W}{W}",
        &["Human", "Samurai", "Noble"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Flash, Convoke, DoubleStrike])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().other().tapped(true),
        ability: Box::new(Ability::Keyword(Hexproof)),
    }))
}
