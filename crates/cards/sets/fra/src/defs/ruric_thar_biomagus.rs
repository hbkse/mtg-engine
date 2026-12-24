use crate::ids::RURIC_THAR_BIOMAGUS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Ruric Thar, Biomagus: Flying Prowess, prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn twice.) Whenever Ruric Thar becomes the target of a spell or ability an opponent controls, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RURIC_THAR_BIOMAGUS,
        "Ruric Thar, Biomagus",
        "{4}{U}{U}",
        &["Ogre", "Crab", "Wizard"],
        4,
        6,
    )
    .legendary()
    .with_keywords(&[Flying])
    // Rule 702.108b: each instance triggers separately.
    .with_ability(Ability::prowess().with_text("Prowess, prowess"))
    .with_ability(Ability::prowess().with_text("Prowess, prowess"))
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Opponent),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever Ruric Thar becomes the target of a spell or ability an opponent controls, draw a card."),
    )
}
