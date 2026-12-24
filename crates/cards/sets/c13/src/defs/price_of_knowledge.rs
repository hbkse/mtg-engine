use crate::helpers::*;
use crate::ids::PRICE_OF_KNOWLEDGE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Price of Knowledge: Players have no maximum hand size.
// At the beginning of each opponent's upkeep, this enchantment deals damage to that player equal to the number of cards in that player's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRICE_OF_KNOWLEDGE, "Price of Knowledge", "{6}{B}")
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Any,
            ability: Box::new(StaticAbility::NoMaximumHandSize),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Opponent),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: count(
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer),
                    ),
                },
            )
            .with_text("At the beginning of each opponent's upkeep, this enchantment deals damage to that player equal to the number of cards in that player's hand."),
        )
}
