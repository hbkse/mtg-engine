use crate::ids::NEW_BENALIA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// New Benalia: This land enters tapped.
// When this land enters, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(NEW_BENALIA, "New Benalia")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::when_enters(Effect::scry(1)).with_text("When this land enters, scry 1."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::White))
}
