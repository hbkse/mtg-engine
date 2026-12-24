use crate::helpers::*;
use crate::ids::HEART_WARDEN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Heart Warden: {T}: Add {G}.
// {2}, Sacrifice this creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEART_WARDEN,
        "Heart Warden",
        "{1}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::SacrificeThis],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, Sacrifice this creature: Draw a card."),
    )
}
