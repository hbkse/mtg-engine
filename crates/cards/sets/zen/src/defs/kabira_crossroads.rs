use crate::ids::KABIRA_CROSSROADS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Kabira Crossroads: This land enters tapped.
// When this land enters, you gain 2 life.
// {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(KABIRA_CROSSROADS, "Kabira Crossroads")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::when_enters(Effect::gain_life(2))
                .with_text("When this land enters, you gain 2 life."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::White))
}
