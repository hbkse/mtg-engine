use crate::helpers::*;
use crate::ids::BILLIARD_ROOM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Billiard Room: This land enters tapped.
// {T}: Add {B} or {R}.
// {4}, {T}: Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::land(BILLIARD_ROOM, "Billiard Room")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::Black, ManaType::Red]))
        .with_ability(
            Ability::activated(vec![mana("{4}"), Cost::Tap], vec![], Effect::investigate())
                .with_text("{4}, {T}: Investigate. (Create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")"),
        )
}
