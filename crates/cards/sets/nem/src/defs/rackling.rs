use crate::helpers::*;
use crate::ids::RACKLING;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Rackling: At the beginning of each opponent's upkeep, this creature deals X damage to that player, where X is 3 minus the number of cards in their hand.
pub fn card() -> CardDefinition {
    let hand = || count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer));
    CardDefinition::creature(
        RACKLING,
        "Rackling",
        "{4}",
        &["Phyrexian", "Construct"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Minus(Box::new(Amount::Fixed(3)), Box::new(hand())),
            },
        )
        .with_text("At the beginning of each opponent's upkeep, this creature deals X damage to that player, where X is 3 minus the number of cards in their hand."),
    )
}
