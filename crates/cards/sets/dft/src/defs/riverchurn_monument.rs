use crate::helpers::*;
use crate::ids::RIVERCHURN_MONUMENT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Riverchurn Monument: {1}, {T}: Any number of target players each mill two cards. (Each of them puts the top two cards of their library into their graveyard.)
// Exhaust — {2}{U}{U}, {T}: Any number of target players each mill cards equal to the number of cards in their graveyard. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RIVERCHURN_MONUMENT, "Riverchurn Monument", "{1}{U}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::player().any_number()],
                Effect::Mill {
                    player: PlayerRef::EachTargetPlayer,
                    count: Amount::Fixed(2),
                },
            )
            .with_text("{1}, {T}: Any number of target players each mill two cards."),
        )
        .with_ability(
            Ability::exhaust(
                vec![mana("{2}{U}{U}"), Cost::Tap],
                vec![TargetSpec::player().any_number()],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachTargetPlayer,
                    effect: Box::new(Effect::Mill {
                        player: PlayerRef::ThatPlayer,
                        count: count(
                            ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                        ),
                    }),
                },
                false,
            )
            .with_text("Exhaust — {2}{U}{U}, {T}: Any number of target players each mill cards equal to the number of cards in their graveyard."),
        )
}
