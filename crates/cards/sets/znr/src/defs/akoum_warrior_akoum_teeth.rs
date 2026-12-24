use crate::ids::AKOUM_WARRIOR_AKOUM_TEETH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Akoum Warrior: Trample
// // Akoum Teeth: This land enters tapped.
// {T}: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKOUM_WARRIOR_AKOUM_TEETH,
        "Akoum Warrior",
        "{5}{R}",
        &["Minotaur", "Warrior"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_modal_back_face(
        CardDefinition::land(AKOUM_WARRIOR_AKOUM_TEETH, "Akoum Teeth")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana(ManaType::Red)),
    )
}
