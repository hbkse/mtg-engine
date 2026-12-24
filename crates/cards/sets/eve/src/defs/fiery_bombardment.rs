use crate::helpers::*;
use crate::ids::FIERY_BOMBARDMENT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Fiery Bombardment: Chroma — {2}, Sacrifice a creature: This enchantment deals damage to any target equal to the number of red mana symbols in the sacrificed creature's mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FIERY_BOMBARDMENT, "Fiery Bombardment", "{1}{R}").with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                // Rule 107.4e: hybrid symbols count; a token has no mana cost.
                amount: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::ManaSymbols(Color::Red),
                },
            },
        )
        .with_text("Chroma — {2}, Sacrifice a creature: This enchantment deals damage to any target equal to the number of red mana symbols in the sacrificed creature's mana cost."),
    )
}
