use crate::ids::SUMMIT_SENTINEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Summit Sentinel: When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUMMIT_SENTINEL,
        "Summit Sentinel",
        "{1}{U}",
        &["Elemental", "Soldier"],
        1,
        3,
    )
    .with_ability(
        Ability::when_dies(Effect::draw(1)).with_text("When this creature dies, draw a card."),
    )
}
