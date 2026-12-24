use crate::helpers::*;
use crate::ids::LOYAL_FIRE_SAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Loyal Fire Sage: Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)
// {5}: Create a 1/1 white Ally creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOYAL_FIRE_SAGE,
        "Loyal Fire Sage",
        "{2}{R}",
        &["Human", "Cleric", "Ally"],
        3,
        3,
    )
    .with_ability(Ability::firebending(1))
    .with_ability(
        Ability::activated(vec![mana("{5}")], vec![], create_ally(1))
            .with_text("{5}: Create a 1/1 white Ally creature token."),
    )
}
