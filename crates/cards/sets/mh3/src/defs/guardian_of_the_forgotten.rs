use crate::helpers::*;
use crate::ids::GUARDIAN_OF_THE_FORGOTTEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Guardian of the Forgotten: Vigilance
// Whenever a modified creature you control dies, manifest the top card of your library. (Equipment, Auras you control, and counters are modifications. To manifest a card, put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIAN_OF_THE_FORGOTTEN,
        "Guardian of the Forgotten",
        "{3}{W}",
        &["Elephant", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        // Rules 603.10a, 700.9: modified as it last existed, itself
        // included.
        Ability::triggered(
            Trigger::dies(creatures_you_control().modified(true)),
            vec![],
            Effect::manifest_top(1),
        )
        .with_text(
            "Whenever a modified creature you control dies, manifest the top card of your library.",
        ),
    )
}
