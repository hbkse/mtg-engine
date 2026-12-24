use crate::helpers::*;
use crate::ids::TYMORAS_INVOKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tymora's Invoker: Sleight of Hand — {8}: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TYMORAS_INVOKER,
        "Tymora's Invoker",
        "{1}{U}",
        &["Orc", "Rogue"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(vec![mana("{8}")], vec![], Effect::draw(2))
            .with_text("Sleight of Hand — {8}: Draw two cards."),
    )
}
