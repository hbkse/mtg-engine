use crate::helpers::*;
use crate::ids::SELKIE_HEDGE_MAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Selkie Hedge-Mage: When this creature enters, if you control two or more Forests, you may gain 3 life.
// When this creature enters, if you control two or more Islands, you may return target tapped creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELKIE_HEDGE_MAGE,
        "Selkie Hedge-Mage",
        "{2}{G/U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .subtype("Forest"),
                2,
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(3)),
            },
        )
        .with_text("When this creature enters, if you control two or more Forests, you may gain 3 life."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .subtype("Island"),
                2,
            ),
            // A required target; the effect is chosen on resolution.
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, if you control two or more Islands, you may return target tapped creature to its owner's hand."),
    )
}
