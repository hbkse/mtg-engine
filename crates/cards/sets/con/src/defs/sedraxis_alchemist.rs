use crate::helpers::*;
use crate::ids::SEDRAXIS_ALCHEMIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sedraxis Alchemist: When this creature enters, if you control a blue permanent, return target nonland permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEDRAXIS_ALCHEMIST,
        "Sedraxis Alchemist",
        "{2}{B}",
        &["Zombie", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            you_control_one(ObjectFilter::permanent().color(Color::Blue)),
            vec![TargetSpec::object(nonland_permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, if you control a blue permanent, return target nonland permanent to its owner's hand."),
    )
}
