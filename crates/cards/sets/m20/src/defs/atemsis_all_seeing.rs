use crate::helpers::*;
use crate::ids::ATEMSIS_ALL_SEEING;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Atemsis, All-Seeing: Flying
// {2}{U}, {T}: Draw two cards, then discard a card.
// Whenever Atemsis deals damage to an opponent, you may reveal your hand. If cards with at least six different mana values are revealed this way, that player loses the game.
pub fn card() -> CardDefinition {
    let hand = || Objects::Matching(ObjectFilter::card_in_hand().you_control());
    CardDefinition::creature(
        ATEMSIS_ALL_SEEING,
        "Atemsis, All-Seeing",
        "{3}{U}{U}{U}",
        &["Sphinx"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}"), Cost::Tap],
            vec![],
            Effect::seq(vec![Effect::draw(2), discard(1)]),
        )
        .with_text("{2}{U}, {T}: Draw two cards, then discard a card."),
    )
    .with_ability(
        // Rule 701.20a: revealing shows the cards to every player.
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Reveal(hand()),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Aggregate {
                                over: hand(),
                                what: Aggregate::DistinctManaValues,
                            },
                            n: 6,
                        },
                        Effect::LoseGame {
                            player: PlayerRef::Triggering,
                        },
                    ),
                ])),
            },
        )
        .with_text("Whenever Atemsis deals damage to an opponent, you may reveal your hand. If cards with at least six different mana values are revealed this way, that player loses the game."),
    )
}
