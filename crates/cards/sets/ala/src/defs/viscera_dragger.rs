use crate::ids::VISCERA_DRAGGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Viscera Dragger: Cycling {2} ({2}, Discard this card: Draw a card.)
// Unearth {1}{B} ({1}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VISCERA_DRAGGER,
        "Viscera Dragger",
        "{3}{B}",
        &["Zombie", "Ogre", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::cycling("{2}"))
    .with_ability(Ability::unearth("{1}{B}"))
}
