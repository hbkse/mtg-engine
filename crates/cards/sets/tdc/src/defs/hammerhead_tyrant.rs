use crate::helpers::*;
use crate::ids::HAMMERHEAD_TYRANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hammerhead Tyrant: Flying
// Whenever you cast a spell, return up to one target nonland permanent an opponent controls with mana value less than or equal to that spell's mana value to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAMMERHEAD_TYRANT, "Hammerhead Tyrant", "{4}{U}{U}", &["Dragon"], 6, 6)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell()),
                vec![
                    TargetSpec::object(
                        nonland_permanent()
                            .opponent_controls()
                            .max_mana_value_amount(Amount::Quantity {
                                of: Objects::Triggering,
                                what: Quantity::ManaValue,
                            }),
                    )
                    .optional(),
                ],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("Whenever you cast a spell, return up to one target nonland permanent an opponent controls with mana value less than or equal to that spell's mana value to its owner's hand."),
        )
}
