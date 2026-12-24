use crate::ids::MONSTROUS_CARABID;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Monstrous Carabid: This creature attacks each combat if able.
// Cycling {B/R} ({B/R}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MONSTROUS_CARABID,
        "Monstrous Carabid",
        "{3}{B}{R}",
        &["Insect"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(Ability::cycling("{B/R}"))
}
