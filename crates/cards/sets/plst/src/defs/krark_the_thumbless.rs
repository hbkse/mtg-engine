use crate::helpers::*;
use crate::ids::KRARK_THE_THUMBLESS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Krark, the Thumbless: Whenever you cast an instant or sorcery spell, flip a coin. If you lose the flip, return that spell to its owner's hand. If you win the flip, copy that spell, and you may choose new targets for the copy.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRARK_THE_THUMBLESS,
        "Krark, the Thumbless",
        "{1}{R}",
        &["Goblin", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[mtg_engine_core::ability::Keyword::Partner])
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::flip_coin(
                // Ruling: copied even if it has left the stack (608.2h).
                Some(Effect::copy_spell(Objects::Triggering)),
                // Ruling: only from the stack; a card that spell has become
                // elsewhere stays where it is.
                Some(Effect::ReturnToHand(Objects::Matching(
                    ObjectFilter::spell().among(Objects::Triggering),
                ))),
            ),
        )
        .with_text("Whenever you cast an instant or sorcery spell, flip a coin. If you lose the flip, return that spell to its owner's hand. If you win the flip, copy that spell, and you may choose new targets for the copy."),
    )
}
