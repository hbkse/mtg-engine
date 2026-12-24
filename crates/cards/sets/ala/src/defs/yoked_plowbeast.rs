use crate::ids::YOKED_PLOWBEAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Yoked Plowbeast: Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YOKED_PLOWBEAST,
        "Yoked Plowbeast",
        "{5}{W}{W}",
        &["Beast"],
        5,
        5,
    )
    .with_ability(Ability::cycling("{2}"))
}
