use crate::ids::QUAGNOTH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Quagnoth: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Shroud (This creature can't be the target of spells or abilities.)
// When a spell or ability an opponent controls causes you to discard this card, return it to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(QUAGNOTH, "Quagnoth", "{5}{G}", &["Beast"], 4, 5)
        .with_keywords(&[Keyword::SplitSecond, Keyword::Shroud])
        .with_ability(
            Ability::triggered(
                Trigger::DiscardThisCausedBy(Who::Opponent),
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("When a spell or ability an opponent controls causes you to discard this card, return it to your hand."),
        )
}
