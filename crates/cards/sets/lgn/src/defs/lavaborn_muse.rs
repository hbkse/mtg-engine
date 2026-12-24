use crate::helpers::*;
use crate::ids::LAVABORN_MUSE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Lavaborn Muse: At the beginning of each opponent's upkeep, if that player has two or fewer cards in hand, this creature deals 3 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LAVABORN_MUSE, "Lavaborn Muse", "{3}{R}", &["Spirit"], 3, 3)
        .with_ability(
            // Rule 603.4: an intervening "if".
            Ability::triggered_if(
                Trigger::step_begins(Step::Upkeep, Who::Opponent),
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: count(
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer),
                    ),
                    n: 3,
                })),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(3),
                },
            )
            .with_text("At the beginning of each opponent's upkeep, if that player has two or fewer cards in hand, this creature deals 3 damage to that player."),
        )
}
