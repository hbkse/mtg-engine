use crate::helpers::*;
use crate::ids::LOUNGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Lounge: This land enters tapped.
// {T}: Add {B} or {G}.
// {4}, {T}: Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::land(LOUNGE, "Lounge")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::Black, ManaType::Green]))
        .with_ability(
            Ability::activated(vec![mana("{4}"), Cost::Tap], vec![], Effect::investigate())
                .with_text("{4}, {T}: Investigate. (Create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")"),
        )
}
