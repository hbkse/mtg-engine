use crate::helpers::*;
use crate::ids::BARD_HEIR_OF_GIRION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bard, Heir of Girion: Reach, vigilance
// Other creatures you control get +1/+1.
// Whenever you attack, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARD_HEIR_OF_GIRION,
        "Bard, Heir of Girion",
        "{2}{W}{U}",
        &["Human", "Archer"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::Vigilance])
    .with_ability(Ability::anthem(creatures_you_control().other(), 1, 1))
    .with_ability(
        Ability::triggered(Trigger::attack(Who::You, 1), vec![], Effect::draw(1))
            .with_text("Whenever you attack, draw a card."),
    )
}
