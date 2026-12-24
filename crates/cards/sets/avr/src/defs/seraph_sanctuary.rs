use crate::ids::SERAPH_SANCTUARY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Seraph Sanctuary: When this land enters, you gain 1 life.
// Whenever an Angel you control enters, you gain 1 life.
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SERAPH_SANCTUARY, "Seraph Sanctuary")
        .with_ability(
            Ability::when_enters(Effect::gain_life(1))
                .with_text("When this land enters, you gain 1 life."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().you_control().subtype("Angel")),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever an Angel you control enters, you gain 1 life."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
}
