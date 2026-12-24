use crate::ids::PUCAS_MISCHIEF;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Puca's Mischief: At the beginning of your upkeep, you may exchange control of target nonland permanent you control and target nonland permanent an opponent controls with equal or lesser mana value.
pub fn card() -> CardDefinition {
    let nonland = || ObjectFilter::permanent().not_type(CardType::Land);
    CardDefinition::enchantment(PUCAS_MISCHIEF, "Puca's Mischief", "{3}{U}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![
                TargetSpec::object(nonland().you_control()),
                // Rules 601.2c / 202.3: compared with the first target.
                TargetSpec::object(nonland().opponent_controls().max_mana_value_amount(
                    Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    },
                )),
            ],
            Effect::Optional {
                effect: Box::new(Effect::ExchangeControl {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                }),
            },
        )
        .with_text("At the beginning of your upkeep, you may exchange control of target nonland permanent you control and target nonland permanent an opponent controls with equal or lesser mana value."),
    )
}
