use crate::ids::TANGLED_FLORAHEDRON_TANGLED_VALE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Tangled Florahedron: {T}: Add {G}.
// // Tangled Vale: This land enters tapped.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TANGLED_FLORAHEDRON_TANGLED_VALE,
        "Tangled Florahedron",
        "{1}{G}",
        &["Elemental"],
        1,
        1,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
    .with_modal_back_face(
        CardDefinition::land(TANGLED_FLORAHEDRON_TANGLED_VALE, "Tangled Vale")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana(ManaType::Green)),
    )
}
