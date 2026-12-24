use crate::ids::NEEDLEVERGE_PATHWAY_PILLARVERGE_PATHWAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Needleverge Pathway: {T}: Add {R}.
// // Pillarverge Pathway: {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(
        NEEDLEVERGE_PATHWAY_PILLARVERGE_PATHWAY,
        "Needleverge Pathway",
    )
    .with_ability(Ability::tap_for_mana(ManaType::Red))
    .with_modal_back_face(
        CardDefinition::land(
            NEEDLEVERGE_PATHWAY_PILLARVERGE_PATHWAY,
            "Pillarverge Pathway",
        )
        .with_ability(Ability::tap_for_mana(ManaType::White)),
    )
}
