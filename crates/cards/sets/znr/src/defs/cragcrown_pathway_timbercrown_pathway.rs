use crate::ids::CRAGCROWN_PATHWAY_TIMBERCROWN_PATHWAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Cragcrown Pathway: {T}: Add {R}.
// // Timbercrown Pathway: {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(CRAGCROWN_PATHWAY_TIMBERCROWN_PATHWAY, "Cragcrown Pathway")
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        .with_modal_back_face(
            CardDefinition::land(CRAGCROWN_PATHWAY_TIMBERCROWN_PATHWAY, "Timbercrown Pathway")
                .with_ability(Ability::tap_for_mana(ManaType::Green)),
        )
}
