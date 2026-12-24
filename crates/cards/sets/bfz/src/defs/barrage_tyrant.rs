use crate::helpers::*;
use crate::ids::BARRAGE_TYRANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Barrage Tyrant: Devoid (This card has no color.)
// {2}{R}, Sacrifice another colorless creature: This creature deals damage equal to the sacrificed creature's power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BARRAGE_TYRANT, "Barrage Tyrant", "{4}{R}", &["Eldrazi"], 5, 3)
        .devoid()
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}{R}"),
                    Cost::SacrificeMatching(creatures_you_control().colorless().other()),
                ],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::PaidForCost,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("{2}{R}, Sacrifice another colorless creature: This creature deals damage equal to the sacrificed creature's power to any target."),
        )
}
