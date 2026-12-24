use crate::helpers::*;
use crate::ids::ESCARPMENT_FORTRESS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Escarpment Fortress: Defender (This creature can't attack.)
// Reach (This creature can block creatures with flying.)
// Other creatures you control get +1/+0.
// Whenever you attack with two or more creatures, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ESCARPMENT_FORTRESS,
        "Escarpment Fortress",
        "{4}{W}",
        &["Wall"],
        3,
        5,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Reach])
    .with_ability(Ability::anthem(creatures_you_control().other(), 1, 0))
    .with_ability(
        Ability::triggered(Trigger::attack(Who::You, 2), vec![], Effect::draw(1))
            .with_text("Whenever you attack with two or more creatures, draw a card."),
    )
}
