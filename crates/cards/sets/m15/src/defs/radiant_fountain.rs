use crate::ids::RADIANT_FOUNTAIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Radiant Fountain: When this land enters, you gain 2 life.
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::land(RADIANT_FOUNTAIN, "Radiant Fountain")
        .with_ability(
            Ability::when_enters(Effect::gain_life(2))
                .with_text("When this land enters, you gain 2 life."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
}
