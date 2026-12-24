use crate::ids::LLANOWAR_VISIONARY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Llanowar Visionary: When this creature enters, draw a card.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LLANOWAR_VISIONARY,
        "Llanowar Visionary",
        "{2}{G}",
        &["Elf", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
}
