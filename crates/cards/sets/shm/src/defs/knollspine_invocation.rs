use crate::helpers::*;
use crate::ids::KNOLLSPINE_INVOCATION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Knollspine Invocation: {X}, Discard a card with mana value X: This enchantment deals X damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KNOLLSPINE_INVOCATION, "Knollspine Invocation", "{1}{R}{R}")
        .with_ability(
        Ability::activated(
            vec![
                mana("{X}"),
                // Rule 107.3: the cost's filter is fixed with the announced X.
                Cost::DiscardMatching(ObjectFilter::card_in_hand().mana_value_amount(Amount::X)),
            ],
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
        .with_text(
            "{X}, Discard a card with mana value X: This enchantment deals X damage to any target.",
        ),
    )
}
