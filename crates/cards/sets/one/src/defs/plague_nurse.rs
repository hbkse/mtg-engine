use crate::helpers::*;
use crate::ids::PLAGUE_NURSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Plague Nurse: Toxic 2
// {2}{G}: Each other creature you control with toxic gains toxic 1 until end of turn. Activate only once each turn. (A player dealt combat damage by a creature with toxic also gets poison counters equal to that creature's total toxic value.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLAGUE_NURSE,
        "Plague Nurse",
        "{3}{G}",
        &["Phyrexian", "Cleric"],
        3,
        4,
    )
    .with_ability(Ability::toxic(2))
    .with_ability(
        Ability::activated_once_per_turn(
            vec![mana("{2}{G}")],
            vec![],
            Effect::gain_ability(
                Objects::Matching(creatures_you_control().with_toxic().other()),
                Ability::toxic(1),
            ),
        )
        .with_text("{2}{G}: Each other creature you control with toxic gains toxic 1 until end of turn. Activate only once each turn."),
    )
}
