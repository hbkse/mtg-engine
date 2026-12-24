use crate::helpers::*;
use crate::ids::ELVISH_SPIRIT_GUIDE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Elvish Spirit Guide: Exile this card from your hand: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_SPIRIT_GUIDE,
        "Elvish Spirit Guide",
        "{2}{G}",
        &["Elf", "Spirit"],
        2,
        2,
    )
    .with_ability(
        // Rules 605.1a / 113.6j: a mana ability whose cost can be paid only from
        // the hand functions there.
        mana_ability(
            vec![Cost::ExileThisFromHand],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green])),
        ),
    )
}
