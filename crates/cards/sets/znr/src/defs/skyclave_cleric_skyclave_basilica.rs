use crate::ids::SKYCLAVE_CLERIC_SKYCLAVE_BASILICA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Skyclave Cleric: When this creature enters, you gain 2 life.
// // Skyclave Basilica: This land enters tapped.
// {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYCLAVE_CLERIC_SKYCLAVE_BASILICA,
        "Skyclave Cleric",
        "{1}{W}",
        &["Kor", "Cleric"],
        1,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(2))
            .with_text("When this creature enters, you gain 2 life."),
    )
    .with_modal_back_face(
        CardDefinition::land(SKYCLAVE_CLERIC_SKYCLAVE_BASILICA, "Skyclave Basilica")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana(ManaType::White)),
    )
}
