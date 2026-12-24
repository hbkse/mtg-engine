use crate::helpers::*;
use crate::ids::FORM_OF_THE_DINOSAUR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Form of the Dinosaur: When this enchantment enters, your life total becomes 15.
// At the beginning of your upkeep, this enchantment deals 15 damage to target creature an opponent controls and that creature deals damage equal to its power to you.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FORM_OF_THE_DINOSAUR, "Form of the Dinosaur", "{4}{R}{R}")
        .with_ability(
            Ability::when_enters(Effect::SetLifeTotal {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(15),
            })
            .with_text("When this enchantment enters, your life total becomes 15."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::object(opponents_creature())],
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Fixed(15),
                    },
                    Effect::DealDamage {
                        from: Objects::Target(0),
                        to: DamageTo::Players(PlayerRef::Controller),
                        amount: Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::Power,
                        },
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, this enchantment deals 15 damage to target creature an opponent controls and that creature deals damage equal to its power to you."),
        )
}
