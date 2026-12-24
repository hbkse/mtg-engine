use crate::ids::BARKCHANNEL_PATHWAY_TIDECHANNEL_PATHWAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Barkchannel Pathway: {T}: Add {G}.
// // Tidechannel Pathway: {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(
        BARKCHANNEL_PATHWAY_TIDECHANNEL_PATHWAY,
        "Barkchannel Pathway",
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
    .with_modal_back_face(
        CardDefinition::land(
            BARKCHANNEL_PATHWAY_TIDECHANNEL_PATHWAY,
            "Tidechannel Pathway",
        )
        .with_ability(Ability::tap_for_mana(ManaType::Blue)),
    )
}
