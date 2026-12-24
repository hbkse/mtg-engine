use crate::helpers::*;
use crate::ids::THOUGHT_SHUCKER;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Thought Shucker: Threshold — {1}{U}: Put a +1/+1 counter on this creature and draw a card. Activate only if there are seven or more cards in your graveyard and only once.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOUGHT_SHUCKER,
        "Thought Shucker",
        "{1}{U}",
        &["Rat", "Rogue"],
        1,
        3,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(threshold()),
            once_ever: true,
            ..ActivatedAbility::new(
                vec![mana("{1}{U}")],
                vec![],
                Effect::seq(vec![plus_one_counter(Objects::This), Effect::draw(1)]),
            )
        })
        .with_text("Threshold — {1}{U}: Put a +1/+1 counter on this creature and draw a card. Activate only if there are seven or more cards in your graveyard and only once."),
    )
}
