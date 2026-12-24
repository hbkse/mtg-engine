use crate::helpers::*;
use crate::ids::GLEAMING_SPLENDOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Gleaming Splendor: Whenever an opponent draws their second card each turn, you create a Treasure token.
// {2}{W}: Two target players each draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GLEAMING_SPLENDOR, "Gleaming Splendor", "{1}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::Opponent, Some(2)),
                vec![],
                Effect::create_tokens(token("hob", token_ids::TREASURE), 1),
            )
            .with_text("Whenever an opponent draws their second card each turn, you create a Treasure token."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}")],
                vec![TargetSpec::player(), TargetSpec::player()],
                Effect::DrawCards {
                    player: PlayerRef::EachTargetPlayer,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{2}{W}: Two target players each draw a card."),
        )
}
