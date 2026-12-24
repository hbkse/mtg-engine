use crate::ids::BLIGHTSTEP_PATHWAY_SEARSTEP_PATHWAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Blightstep Pathway: {T}: Add {B}.
// // Searstep Pathway: {T}: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(BLIGHTSTEP_PATHWAY_SEARSTEP_PATHWAY, "Blightstep Pathway")
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_modal_back_face(
            CardDefinition::land(BLIGHTSTEP_PATHWAY_SEARSTEP_PATHWAY, "Searstep Pathway")
                .with_ability(Ability::tap_for_mana(ManaType::Red)),
        )
}
