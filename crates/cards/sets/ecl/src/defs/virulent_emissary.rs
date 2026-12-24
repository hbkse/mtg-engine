use crate::helpers::*;
use crate::ids::VIRULENT_EMISSARY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Virulent Emissary: Deathtouch
// Whenever another creature you control enters, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIRULENT_EMISSARY,
        "Virulent Emissary",
        "{G}",
        &["Elf", "Assassin"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(another_creature_enters(), vec![], Effect::gain_life(1))
            .with_text("Whenever another creature you control enters, you gain 1 life."),
    )
}
