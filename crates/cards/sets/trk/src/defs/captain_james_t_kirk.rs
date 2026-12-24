use crate::helpers::*;
use crate::ids::CAPTAIN_JAMES_T_KIRK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Captain James T. Kirk: Whenever Captain Kirk enters or attacks, choose one. If you have no cards in hand, choose one or more instead.
// • Discard a card, then draw a card.
// • Create a 1/1 red Officer creature token.
// • Creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_JAMES_T_KIRK,
        "Captain James T. Kirk",
        "{2}{R}",
        &["Human", "Officer"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal_choose(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            None,
            3,
            vec![
                (vec![], Effect::seq(vec![discard(1), Effect::draw(1)])),
                (
                    vec![],
                    Effect::create_tokens(token("trk", token_ids::OFFICER), 1),
                ),
                (
                    vec![],
                    pump_all(creatures_you_control(), Amount::Fixed(1)),
                ),
            ],
        )
        // Rule 700.2d: one, or one or more with no cards in hand.
        .choosing_at_least(1)
        .choosing_amount(Amount::IfElse {
            condition: Box::new(Condition::AmountEquals {
                amount: count(ObjectFilter::card_in_hand().you_own()),
                n: 0,
            }),
            then: Box::new(Amount::Fixed(3)),
            otherwise: Box::new(Amount::Fixed(1)),
        })
        .with_text("Whenever Captain Kirk enters or attacks, choose one. If you have no cards in hand, choose one or more instead."),
    )
}
