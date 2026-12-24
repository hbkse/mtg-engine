use crate::ids::BRANCHLOFT_PATHWAY_BOULDERLOFT_PATHWAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Branchloft Pathway: {T}: Add {G}.
// // Boulderloft Pathway: {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(BRANCHLOFT_PATHWAY_BOULDERLOFT_PATHWAY, "Branchloft Pathway")
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_modal_back_face(
            CardDefinition::land(
                BRANCHLOFT_PATHWAY_BOULDERLOFT_PATHWAY,
                "Boulderloft Pathway",
            )
            .with_ability(Ability::tap_for_mana(ManaType::White)),
        )
}
