use crate::helpers::*;
use crate::ids::ARMORED_KINCALLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Armored Kincaller: When this creature enters, you may reveal a Dinosaur card from your hand. If you do or if you control another Dinosaur, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMORED_KINCALLER,
        "Armored Kincaller",
        "{2}{G}",
        &["Dinosaur"],
        3,
        3,
    )
    .with_ability(
        // With another Dinosaur the life is gained either way; only
        // otherwise is the reveal offered (it never beholds this creature).
        Ability::when_enters(Effect::if_else(
            you_control_one(
                ObjectFilter::permanent()
                    .subtype("Dinosaur")
                    .you_control()
                    .other(),
            ),
            Effect::gain_life(3),
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Behold {
                    filter: ObjectFilter::card_in_hand().subtype("Dinosaur"),
                },
                then: Some(Box::new(Effect::gain_life(3))),
                otherwise: None,
            },
        ))
        .with_text("When this creature enters, you may reveal a Dinosaur card from your hand. If you do or if you control another Dinosaur, you gain 3 life."),
    )
}
