use crate::helpers::*;
use crate::ids::FEVERED_VISIONS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Fevered Visions: At the beginning of each player's end step, that player draws a card. If the player is your opponent and has four or more cards in hand, this enchantment deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FEVERED_VISIONS, "Fevered Visions", "{1}{U}{R}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Triggering,
                    count: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::card_in_hand()
                                .owned_by(ControllerFilter::TriggeringPlayer)
                                .owned_by(ControllerFilter::Opponent),
                        ),
                        n: 4,
                    },
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::Triggering),
                        amount: Amount::Fixed(2),
                    },
                ),
            ]),
        )
        .with_text("At the beginning of each player's end step, that player draws a card. If the player is your opponent and has four or more cards in hand, this enchantment deals 2 damage to that player."),
    )
}
