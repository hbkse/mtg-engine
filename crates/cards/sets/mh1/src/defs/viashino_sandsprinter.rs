use crate::helpers::*;
use crate::ids::VIASHINO_SANDSPRINTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Viashino Sandsprinter: Trample, haste
// At the beginning of the end step, return this creature to its owner's hand. (Return it only if it's on the battlefield.)
// Cycling {R} ({R}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIASHINO_SANDSPRINTER,
        "Viashino Sandsprinter",
        "{1}{R}{R}",
        &["Lizard", "Warrior"],
        4,
        1,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("At the beginning of the end step, return this creature to its owner's hand."),
    )
    .with_ability(Ability::cycling("{R}"))
}
