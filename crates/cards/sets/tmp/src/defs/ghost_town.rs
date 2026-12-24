use crate::helpers::*;
use crate::ids::GHOST_TOWN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::ManaType;

// Ghost Town: {T}: Add {C}.
// {0}: Return this land to its owner's hand. Activate only if it's not your turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(GHOST_TOWN, "Ghost Town")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            activated(
                vec![mana("{0}")],
                vec![],
                Effect::ReturnToHand(Objects::This),
                false,
                false,
                Some(Condition::Not(Box::new(Condition::YourTurn))),
            )
            .with_text(
                "{0}: Return this land to its owner's hand. Activate only if it's not your turn.",
            ),
        )
}
