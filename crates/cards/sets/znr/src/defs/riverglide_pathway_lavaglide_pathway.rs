use crate::ids::RIVERGLIDE_PATHWAY_LAVAGLIDE_PATHWAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Riverglide Pathway: {T}: Add {U}.
// // Lavaglide Pathway: {T}: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(RIVERGLIDE_PATHWAY_LAVAGLIDE_PATHWAY, "Riverglide Pathway")
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
        .with_modal_back_face(
            CardDefinition::land(RIVERGLIDE_PATHWAY_LAVAGLIDE_PATHWAY, "Lavaglide Pathway")
                .with_ability(Ability::tap_for_mana(ManaType::Red)),
        )
}
