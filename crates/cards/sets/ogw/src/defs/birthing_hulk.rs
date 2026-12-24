use crate::helpers::*;
use crate::ids::BIRTHING_HULK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Birthing Hulk: Devoid (This card has no color.)
// When this creature enters, create two 1/1 colorless Eldrazi Scion creature tokens. They have "Sacrifice this token: Add {C}." ({C} represents colorless mana.)
// {1}{C}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BIRTHING_HULK, "Birthing Hulk", "{6}{G}", &["Eldrazi", "Drone"], 5, 4)
        .devoid()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("ogw", token_ids::ELDRAZI_SCION), 2),
            )
            .with_text("When this creature enters, create two 1/1 colorless Eldrazi Scion creature tokens. They have \"Sacrifice this token: Add {C}.\" ({C} represents colorless mana.)"),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{C}")],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("{1}{C}: Regenerate this creature."),
        )
}
