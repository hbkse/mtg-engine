use crate::helpers::*;
use crate::ids::HARBINGER_OF_THE_TIDES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Harbinger of the Tides: You may cast this spell as though it had flash if you pay {2} more to cast it. When this creature enters, you may return target tapped creature an opponent controls to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARBINGER_OF_THE_TIDES,
        "Harbinger of the Tides",
        "{U}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::FlashIfPaying(cost("{2}")))
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![
            TargetSpec::object(ObjectFilter::creature().opponent_controls().tapped(true)),
        ],
        Effect::Optional {
            effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
        },
    ).with_text("When this creature enters, you may return target tapped creature an opponent controls to its owner's hand."))
}
