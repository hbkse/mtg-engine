use crate::helpers::*;
use crate::ids::MNEMONIC_SLIVER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mnemonic Sliver: All Slivers have "{2}, Sacrifice this permanent: Draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MNEMONIC_SLIVER,
        "Mnemonic Sliver",
        "{2}{U}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(slivers_have(
        Ability::activated(
            vec![mana("{2}"), Cost::SacrificeThis],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, Sacrifice this permanent: Draw a card."),
    ))
}
