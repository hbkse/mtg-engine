use crate::ids::ADVENTURERS_INN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Colorless;

// Adventurer's Inn: When this land enters, you gain 2 life.
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::land(ADVENTURERS_INN, "Adventurer's Inn")
        .with_subtypes(&["Town"])
        .with_ability(
            Ability::when_enters(Effect::gain_life(2))
                .with_text("When this land enters, you gain 2 life."),
        )
        .with_ability(Ability::tap_for_mana(Colorless))
}
