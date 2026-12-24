use crate::helpers::*;
use crate::ids::CONSUMING_TIDE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Consuming Tide: Each player chooses a nonland permanent they control. Return all nonland permanents not chosen this way to their owners' hands. Then you draw a card for each opponent who has more cards in their hand than you.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONSUMING_TIDE, "Consuming Tide", "{2}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    add_to_chosen: true,
                    chooser: PlayerRef::ThatPlayer,
                    filter: nonland_permanent().controlled_by_that_player(),
                    count: Amount::Fixed(1),
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }),
            }
            .named("chosen"),
            Effect::ReturnToHand(Objects::Matching(
                nonland_permanent().other_than(Objects::named("chosen")),
            )),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::CountPlayers {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(count(
                                ObjectFilter::card_in_hand().controlled_by_that_player(),
                            )),
                            Box::new(count(ObjectFilter::card_in_hand().you_control())),
                        ),
                        n: 1,
                    }),
                },
            },
        ]),
    )
}
