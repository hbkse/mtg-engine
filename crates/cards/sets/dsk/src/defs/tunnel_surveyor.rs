use crate::helpers::*;
use crate::ids::TUNNEL_SURVEYOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Tunnel Surveyor: When this creature enters, create a 1/1 white Glimmer enchantment creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TUNNEL_SURVEYOR,
        "Tunnel Surveyor",
        "{2}{U}",
        &["Human", "Detective"],
        2,
        2,
    )
    .with_ability(Ability::when_enters(create_glimmer()).with_text(
        "When this creature enters, create a 1/1 white Glimmer enchantment creature token.",
    ))
}
