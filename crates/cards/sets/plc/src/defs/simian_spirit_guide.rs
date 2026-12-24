use crate::helpers::*;
use crate::ids::SIMIAN_SPIRIT_GUIDE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Simian Spirit Guide: Exile this card from your hand: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIMIAN_SPIRIT_GUIDE,
        "Simian Spirit Guide",
        "{2}{R}",
        &["Ape", "Spirit"],
        2,
        2,
    )
    // Rules 605.1a / 113.6j: a mana ability whose cost can be paid only
    // from the hand functions there.
    .with_ability(mana_ability(
        vec![Cost::ExileThisFromHand],
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Red])),
    ))
}
