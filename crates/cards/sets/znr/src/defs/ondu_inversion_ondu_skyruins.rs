use crate::helpers::*;
use crate::ids::ONDU_INVERSION_ONDU_SKYRUINS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;

// Ondu Inversion: Destroy all nonland permanents.
// // Ondu Skyruins: This land enters tapped.
// {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ONDU_INVERSION_ONDU_SKYRUINS, "Ondu Inversion", "{6}{W}{W}")
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(nonland_permanent())),
        )
        .with_modal_back_face(
            CardDefinition::land(ONDU_INVERSION_ONDU_SKYRUINS, "Ondu Skyruins")
                .with_ability(Ability::enters_tapped())
                .with_ability(Ability::tap_for_mana(ManaType::White)),
        )
}
