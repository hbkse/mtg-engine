use crate::helpers::*;
use crate::ids::KOZILEK_THE_GREAT_DISTORTION;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kozilek, the Great Distortion: When you cast this spell, if you have fewer than seven cards in hand, draw cards equal to the difference.
// Menace
// Discard a card with mana value X: Counter target spell with mana value X.
pub fn card() -> CardDefinition {
    let hand = || count(ObjectFilter::card_in_hand().you_control());
    CardDefinition::creature(
        KOZILEK_THE_GREAT_DISTORTION,
        "Kozilek, the Great Distortion",
        "{8}{C}{C}",
        &["Eldrazi"],
        12,
        12,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::you_cast_this_spell(),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: hand(),
                n: 7,
            })),
            vec![],
            Effect::DrawCards {
                player: mtg_engine_core::effect::PlayerRef::Controller,
                count: Amount::Minus(Box::new(Amount::Fixed(7)), Box::new(hand())),
            },
        )
        .with_text("When you cast this spell, if you have fewer than seven cards in hand, draw cards equal to the difference."),
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().mana_value_amount(Amount::X),
            )],
            vec![TargetSpec::object(
                ObjectFilter::spell().mana_value_amount(Amount::X),
            )],
            Effect::counter(0),
        )
        .with_text("Discard a card with mana value X: Counter target spell with mana value X."),
    )
}
