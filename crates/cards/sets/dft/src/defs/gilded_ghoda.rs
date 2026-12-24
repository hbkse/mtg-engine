use crate::helpers::*;
use crate::ids::GILDED_GHODA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Gilded Ghoda: Whenever this creature attacks while saddled, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Saddle 1 (Tap any number of other creatures you control with total power 1 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GILDED_GHODA,
        "Gilded Ghoda",
        "{1}{R}",
        &["Horse", "Mount"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            Effect::create_tokens(token("dft", token_ids::TREASURE), 1),
        )
        .with_text("Whenever this creature attacks while saddled, create a Treasure token."),
    )
    .with_ability(Ability::saddle(1))
}
