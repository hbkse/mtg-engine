use crate::helpers::*;
use crate::ids::SQUEAKING_PIE_SNEAK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Squeaking Pie Sneak: As an additional cost to cast this spell, reveal a Goblin card from your hand or pay {3}.
// Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SQUEAKING_PIE_SNEAK,
        "Squeaking Pie Sneak",
        "{1}{B}",
        &["Goblin", "Rogue"],
        2,
        2,
    )
    .with_ability(Ability::AdditionalCost(Cost::OneOf(vec![
        Cost::RevealFromHand(ObjectFilter::card_in_hand().subtype("Goblin")),
        mana("{3}"),
    ])))
    .with_keywords(&[Keyword::Fear])
}
