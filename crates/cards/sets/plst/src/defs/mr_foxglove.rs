use crate::helpers::*;
use crate::ids::MR_FOXGLOVE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Mr. Foxglove: Lifelink
// Whenever Mr. Foxglove attacks, draw cards equal to the number of cards in defending player's hand minus the number of cards in your hand. If you didn't draw cards this way, you may put a creature card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MR_FOXGLOVE,
        "Mr. Foxglove",
        "{2}{G}{W}{U}",
        &["Fox", "Rogue"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                // Rule 107.1b: a difference below 0 draws nothing.
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Minus(
                        Box::new(count(
                            ObjectFilter::card_in_hand()
                                .owned_by(ControllerFilter::DefendingPlayer),
                        )),
                        Box::new(cards_in_your_hand()),
                    ),
                }
                .named("drawn"),
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: Amount::named("drawn"),
                        n: 1,
                    },
                    Effect::seq(vec![]),
                    Effect::seq(vec![
                        // "You may": choosing none puts nothing.
                        Effect::ChooseObjects {
                            chooser: PlayerRef::Controller,
                            filter: ObjectFilter::card_in_hand()
                                .you_own()
                                .with_type(CardType::Creature),
                            count: Amount::Fixed(1),
                            add_to_chosen: false,
                            per_type: false,
                            up_to: true,
                            together: vec![],
                        }
                        .named("chosen"),
                        Effect::put_onto_battlefield(Objects::named("chosen")),
                    ]),
                ),
            ]),
        )
        .with_text("Whenever Mr. Foxglove attacks, draw cards equal to the number of cards in defending player's hand minus the number of cards in your hand. If you didn't draw cards this way, you may put a creature card from your hand onto the battlefield."),
    )
}
