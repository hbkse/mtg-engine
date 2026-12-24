use crate::helpers::*;
use crate::ids::BATTLE_ANGELS_OF_TYR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

/// Rule 608.2h: whether the player dealt the damage has more of these than
/// each other player.
fn more_than_each_other(of: impl Fn(ControllerFilter) -> Amount) -> Condition {
    Condition::Not(Box::new(Condition::ForAnyPlayer {
        players: PlayerRef::EachOtherThanTriggering,
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(of(ControllerFilter::ThatPlayer)),
                Box::new(of(ControllerFilter::TriggeringPlayer)),
            ),
            n: 0,
        }),
    }))
}

// Battle Angels of Tyr: Flying, myriad
// Whenever this creature deals combat damage to a player, draw a card if that player has more cards in hand than each other player. Then you create a Treasure token if that player controls more lands than each other player. Then you gain 3 life if that player has more life than each other player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BATTLE_ANGELS_OF_TYR, "Battle Angels of Tyr", "{2}{W}{W}", &["Angel", "Knight"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::myriad())
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    Effect::when(
                        more_than_each_other(|whose| count(ObjectFilter::card_in_hand().owned_by(whose))),
                        Effect::draw(1),
                    ),
                    Effect::when(
                        more_than_each_other(|whose| {
                            count(ObjectFilter::permanent().with_type(CardType::Land).controlled_by(whose))
                        }),
                        Effect::create_tokens(token("clb", token_ids::TREASURE), 1),
                    ),
                    Effect::when(
                        Condition::Not(Box::new(Condition::ForAnyPlayer {
                            players: PlayerRef::EachOtherThanTriggering,
                            condition: Box::new(Condition::AmountAtLeast {
                                amount: Amount::Minus(
                                    Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                                    Box::new(Amount::LifeOf(PlayerRef::Triggering)),
                                ),
                                n: 0,
                            }),
                        })),
                        Effect::gain_life(3),
                    ),
                ]),
            )
            .with_text("Whenever this creature deals combat damage to a player, draw a card if that player has more cards in hand than each other player. Then you create a Treasure token if that player controls more lands than each other player. Then you gain 3 life if that player has more life than each other player."),
        )
}
