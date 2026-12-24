use crate::helpers::*;
use crate::ids::INCISOR_GLIDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};

// Incisor Glider: Flying
// Corrupted — Whenever this creature attacks, if an opponent has three or more poison counters, creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INCISOR_GLIDER,
        "Incisor Glider",
        "{1}{W}",
        &["Phyrexian", "Construct"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            corrupted(),
            vec![],
            pump_team(1, 1),
        )
        .with_text("Whenever this creature attacks, if an opponent has three or more poison counters, creatures you control get +1/+1 until end of turn."),
    )
}
