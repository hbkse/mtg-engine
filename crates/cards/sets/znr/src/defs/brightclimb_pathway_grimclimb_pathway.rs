use crate::ids::BRIGHTCLIMB_PATHWAY_GRIMCLIMB_PATHWAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Brightclimb Pathway: {T}: Add {W}.
// // Grimclimb Pathway: {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(BRIGHTCLIMB_PATHWAY_GRIMCLIMB_PATHWAY, "Brightclimb Pathway")
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_modal_back_face(
            CardDefinition::land(BRIGHTCLIMB_PATHWAY_GRIMCLIMB_PATHWAY, "Grimclimb Pathway")
                .with_ability(Ability::tap_for_mana(ManaType::Black)),
        )
}
