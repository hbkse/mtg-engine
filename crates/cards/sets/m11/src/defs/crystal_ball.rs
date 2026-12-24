use crate::helpers::*;
use crate::ids::CRYSTAL_BALL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Crystal Ball: {1}, {T}: Scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CRYSTAL_BALL, "Crystal Ball", "{3}").with_ability(
        Ability::activated(vec![mana("{1}"), Cost::Tap], vec![], Effect::scry(2))
            .with_text("{1}, {T}: Scry 2."),
    )
}
