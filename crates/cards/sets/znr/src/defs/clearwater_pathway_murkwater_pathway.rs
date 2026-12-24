use crate::ids::CLEARWATER_PATHWAY_MURKWATER_PATHWAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Clearwater Pathway: {T}: Add {U}.
// // Murkwater Pathway: {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(CLEARWATER_PATHWAY_MURKWATER_PATHWAY, "Clearwater Pathway")
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
        .with_modal_back_face(
            CardDefinition::land(CLEARWATER_PATHWAY_MURKWATER_PATHWAY, "Murkwater Pathway")
                .with_ability(Ability::tap_for_mana(ManaType::Black)),
        )
}
