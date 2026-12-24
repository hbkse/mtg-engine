use crate::ids::DOKUCHI_SHADOW_WALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Dokuchi Shadow-Walker: Ninjutsu {3}{B} ({3}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOKUCHI_SHADOW_WALKER,
        "Dokuchi Shadow-Walker",
        "{4}{B}{B}",
        &["Ogre", "Ninja"],
        5,
        5,
    )
    .with_ability(Ability::ninjutsu("{3}{B}"))
}
