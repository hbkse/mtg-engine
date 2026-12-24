use crate::ids::STREET_WRAITH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Street Wraith: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
// Cycling—Pay 2 life. (Pay 2 life, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STREET_WRAITH,
        "Street Wraith",
        "{3}{B}{B}",
        &["Wraith"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Swampwalk])
    .with_ability(Ability::cycling_with(
        "",
        vec![Cost::PayLife(2)],
        "Pay 2 life.",
    ))
}
