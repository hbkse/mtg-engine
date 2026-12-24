use crate::helpers::*;
use crate::ids::ENCAMPMENT_KEEPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Encampment Keeper: First strike
// {7}{W}, {T}, Sacrifice this creature: Creatures you control get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENCAMPMENT_KEEPER,
        "Encampment Keeper",
        "{W}",
        &["Dog"],
        1,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::activated(
            vec![mana("{7}{W}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            pump_team(2, 2),
        )
        .with_text("{7}{W}, {T}, Sacrifice this creature: Creatures you control get +2/+2 until end of turn."),
    )
}
