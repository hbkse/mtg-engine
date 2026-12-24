use crate::helpers::*;
use crate::ids::BALOTH_NULL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Baloth Null: When this creature enters, return up to two target creature cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BALOTH_NULL, "Baloth Null", "{4}{B}{G}", &["Zombie", "Beast"], 4, 5)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(Amount::Fixed(2))],
                Effect::ReturnToHand(Objects::EachTarget),
            )
            .with_text("When this creature enters, return up to two target creature cards from your graveyard to your hand."),
        )
}
