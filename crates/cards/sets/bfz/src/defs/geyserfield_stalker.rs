use crate::helpers::*;
use crate::ids::GEYSERFIELD_STALKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Geyserfield Stalker: Menace
// Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEYSERFIELD_STALKER,
        "Geyserfield Stalker",
        "{4}{B}",
        &["Elemental"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn."),
    )
}
