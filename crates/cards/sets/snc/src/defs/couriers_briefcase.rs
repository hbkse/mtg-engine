use crate::helpers::*;
use crate::ids::COURIERS_BRIEFCASE;
use crate::token_ids;
use crate::tokens::sacrifice_for_mana;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Courier's Briefcase: When this artifact enters, create a 1/1 green and white Citizen creature token.
// {T}, Sacrifice this artifact: Add one mana of any color.
// {W}{U}{B}{R}{G}, {T}, Sacrifice this artifact: Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COURIERS_BRIEFCASE, "Courier's Briefcase", "{1}{G}")
        .with_subtypes(&["Treasure"])
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("snc", token_ids::CITIZEN_1_1_WHITE_GREEN),
                1,
            ))
            .with_text(
                "When this artifact enters, create a 1/1 green and white Citizen creature token.",
            ),
        )
        .with_ability(sacrifice_for_mana(1))
        .with_ability(
            Ability::activated(
                vec![mana("{W}{U}{B}{R}{G}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(3),
            )
            .with_text("{W}{U}{B}{R}{G}, {T}, Sacrifice this artifact: Draw three cards."),
        )
}
