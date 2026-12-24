use crate::helpers::*;
use crate::ids::PONTIFF_OF_BLIGHT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Pontiff of Blight: Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)
// Other creatures you control have extort. (If a creature has multiple instances of extort, each triggers separately.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PONTIFF_OF_BLIGHT,
        "Pontiff of Blight",
        "{4}{B}{B}",
        &["Zombie", "Cleric"],
        2,
        7,
    )
    .with_ability(Ability::extort())
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().other(),
        ability: Box::new(Ability::extort()),
    }))
}
