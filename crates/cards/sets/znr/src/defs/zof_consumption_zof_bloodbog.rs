use crate::helpers::*;
use crate::ids::ZOF_CONSUMPTION_ZOF_BLOODBOG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Zof Consumption: Each opponent loses 4 life and you gain 4 life.
// // Zof Bloodbog: This land enters tapped.
// {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ZOF_CONSUMPTION_ZOF_BLOODBOG, "Zof Consumption", "{4}{B}{B}")
        .spell(vec![], drain(4))
        .with_modal_back_face(
            CardDefinition::land(ZOF_CONSUMPTION_ZOF_BLOODBOG, "Zof Bloodbog")
                .with_ability(Ability::enters_tapped())
                .with_ability(Ability::tap_for_mana(ManaType::Black)),
        )
}
