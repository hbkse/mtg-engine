use crate::helpers::*;
use crate::ids::HYALOPTEROUS_LEMURE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Hyalopterous Lemure: {0}: This creature gets -1/-0 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HYALOPTEROUS_LEMURE,
        "Hyalopterous Lemure",
        "{4}{B}",
        &["Spirit"],
        4,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![],
            vec![],
            pump_and_grant(Objects::This, -1, 0, Keyword::Flying),
        )
        .with_text("{0}: This creature gets -1/-0 and gains flying until end of turn."),
    )
}
