use crate::ids::DARKBORE_PATHWAY_SLITHERBORE_PATHWAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Darkbore Pathway: {T}: Add {B}.
// // Slitherbore Pathway: {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(DARKBORE_PATHWAY_SLITHERBORE_PATHWAY, "Darkbore Pathway")
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_modal_back_face(
            CardDefinition::land(DARKBORE_PATHWAY_SLITHERBORE_PATHWAY, "Slitherbore Pathway")
                .with_ability(Ability::tap_for_mana(ManaType::Green)),
        )
}
