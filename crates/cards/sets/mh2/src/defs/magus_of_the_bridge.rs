use crate::helpers::*;
use crate::ids::MAGUS_OF_THE_BRIDGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Magus of the Bridge: Whenever a nontoken creature is put into your graveyard from the battlefield, create a 2/2 black Zombie creature token.
// When a creature is put into an opponent's graveyard from the battlefield, exile this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAGUS_OF_THE_BRIDGE, "Magus of the Bridge", "{B}{B}{B}", &["Human", "Wizard"], 4, 4)
        // Rule 400.3: "your graveyard" is its owner's, whoever controlled it.
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().token(false).you_own()),
                vec![],
                Effect::create_tokens(token("mh2", token_ids::ZOMBIE_2_2_BLACK), 1),
            )
            .with_text("Whenever a nontoken creature is put into your graveyard from the battlefield, create a 2/2 black Zombie creature token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().owned_by(ControllerFilter::Opponent)),
                vec![],
                // Rules 400.7 / 400.7e: not the card it became if it left the
                // battlefield, unless its own move there is what triggered
                // this (its owner is an opponent).
                Effect::exile(Objects::This),
            )
            .with_text("When a creature is put into an opponent's graveyard from the battlefield, exile this creature."),
        )
}
