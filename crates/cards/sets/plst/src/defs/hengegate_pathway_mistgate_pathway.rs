use crate::ids::HENGEGATE_PATHWAY_MISTGATE_PATHWAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Hengegate Pathway: {T}: Add {W}.
// // Mistgate Pathway: {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(HENGEGATE_PATHWAY_MISTGATE_PATHWAY, "Hengegate Pathway")
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_modal_back_face(
            CardDefinition::land(HENGEGATE_PATHWAY_MISTGATE_PATHWAY, "Mistgate Pathway")
                .with_ability(Ability::tap_for_mana(ManaType::Blue)),
        )
}
