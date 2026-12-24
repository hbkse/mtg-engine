use crate::helpers::*;
use crate::ids::GLARING_FLESHRAKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Glaring Fleshraker: Whenever you cast a colorless spell, create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice this token: Add {C}."
// Whenever another colorless creature you control enters, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLARING_FLESHRAKER, "Glaring Fleshraker", "{2}{C}", &["Eldrazi", "Drone"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().colorless()),
                vec![],
                Effect::create_tokens(token("mh3", token_ids::ELDRAZI_SPAWN), 1),
            )
            .with_text("Whenever you cast a colorless spell, create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\""),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().colorless().other()),
                vec![],
                damage_each_opponent(1),
            )
            .with_text("Whenever another colorless creature you control enters, this creature deals 1 damage to each opponent."),
        )
}
